# Reflekt

A journal that reads along. Write an entry and Claude replies with its mood, themes and a question to think about. Next.js on Vercel, Rust Lambdas on AWS.

**Live:** [reflect.ericgitangu.com](https://reflect.ericgitangu.com) · [Privacy](https://reflect.ericgitangu.com/privacy) · [Terms](https://reflect.ericgitangu.com/terms)

This is a personal project run by one person. It is pay-per-use throughout, with nothing left running when nobody is writing.

## What it does

| | |
|---|---|
| **Journal** | Create, edit, tag, search and export entries, with a mood on each |
| **AI insights** | Every saved or edited entry is analysed: sentiment, keywords, suggested categories, an observation and a reflective question |
| **Writing prompts** | A daily prompt, a small library by category, and new prompts generated from themes and a mood you choose (5 a day) |
| **Rewards** | Points, levels, streaks and achievements for writing |
| **Analytics** | Mood and writing trends |
| **Account** | Google sign-in, and self-service deletion of your account and data |

## How it works

```mermaid
flowchart LR
    Browser --> Next["Next.js 14 on Vercel<br/>pages + /api routes"]
    Next --> Google["Google sign-in<br/>(NextAuth)"]
    Next -- "signed JWT" --> GW["API Gateway"]
    GW --> Authz["Authorizer"]
    GW --> API["Entry · Settings · Analytics<br/>Prompts · Gamification · Account"]
    API --> DB[("DynamoDB")]
    API -- "entry events" --> Bus["EventBridge"]
    Bus --> AI["AI service"]
    Bus --> Game["Gamification"]
    AI --> Claude["Anthropic API<br/>claude-haiku-5-5"]
    API -- "prompt generation" --> Claude
    AI --> DB
    Game --> DB
```

The browser only talks to Next.js. Its API routes attach a signed JWT and call API Gateway, where a Lambda authorizer checks it before any service runs.

Analysis is asynchronous. Saving an entry publishes an event, the AI service picks it up, and the insight appears beside the entry a few seconds later. The "Show AI Insights" setting hides the results; it does not stop entries being sent for analysis.

## Stack

| Layer | Technology |
|-------|------------|
| Frontend | Next.js 14 (App Router), React 18, TypeScript, Tailwind, shadcn/ui, Recharts |
| Auth | NextAuth with Google; HS256 JWT to the backend |
| Backend | Rust 1.85 on ARM64 Lambda, API Gateway (REST), EventBridge, DynamoDB |
| AI | Anthropic Messages API |
| Infrastructure | AWS SAM / CloudFormation |

## Data

| Table | Key | Holds |
|-------|-----|-------|
| entries | `id`, `tenant_id` | Title, content, mood, tags, sentiment score |
| insights | `entry_id`, `tenant_id` | Sentiment, keywords, categories, observation, question |
| settings | `tenant_id`, `user_id` | Preferences |
| categories | `id`, `tenant_id` | User-defined categories |
| gamification | `pk`, `sk` | Points, achievements, streaks |
| prompts | `id` | The shared prompt library. Generated prompts are not stored |
| usage | `owner`, `item` | Daily generation counts (expire after a few days) and plan overrides |

Server logs are kept for 30 days.

## Rate limiting and cost control

Generating prompts calls a paid API, so the question is not only "how fast can someone call this" but "what is the most it can cost, and who gets turned away when it reaches that". No single limit answers both, so there are several.

| Layer | Protects against | How |
| --- | --- | --- |
| Request rate | Bursts and runaway clients | API Gateway throttles `POST /prompts/generate` to 1 request a second, burst of 5, across all users |
| Per-user quota | One account draining the budget | A daily count in DynamoDB, by tier, reset at 00:00 UTC |
| Free-tier ceiling | Many accounts doing it together | All free users share 500 generations a day (`DAILY_GENERATION_CEILING`). Paid tiers are not blocked by it |
| Cost per call | Oversized requests | Input is validated (up to 5 themes of 60 characters, mood and category of 40) and output is capped at 600 tokens |

| Tier | Generations a day | Roughly, if used in full every day |
| --- | --- | --- |
| free (default) | 5 | 2 cents a month |
| plus | 25 | 8 cents a month |
| pro | 100 | 30 cents a month |
| unlimited | no cap | |

Costs are estimates, at about $0.0001 a generation on Claude Haiku 5.5.

### Design choices

- **The check and the increment are one write.** A conditional `UpdateItem` adds to the counter only while it is under the limit, so parallel requests can't both take the last slot. An integration test sends 10 at once against a limit of 3.
- **It fails closed.** If the count can't be read or written, nothing is generated.
- **Users aren't charged for our failures.** A generation is given back when the AI provider didn't bill the call. A timeout still counts, because the provider may have charged for it.
- **Refusals say what happened.** Over the personal quota is `429` with `Retry-After` and `X-RateLimit-*` headers. Over the shared ceiling is `503`, since the caller did nothing wrong. The UI shows what's left and when it resets.
- **No new idle cost.** The counters live in an on-demand table and expire through DynamoDB TTL, so there is no Redis to run and no cleanup job.

The trade-off: enough sign-ups can use up the free ceiling and shut out other free users until midnight UTC. A bounded bill was worth more than guaranteed availability for a free feature.

To move a user to another tier, add an item to the usage table: `owner` = `<tenant_id>#<user_id>`, `item` = `PLAN`, `tier` = `plus`, `pro` or `unlimited`. These limits cover prompt generation only; analysis of saved entries is not capped yet.

## Running it locally

You need Node.js, Yarn, and a Google OAuth client.

```bash
cd frontend
cp .env.example .env.local   # fill in Google, NextAuth and API values
yarn install
yarn dev                     # http://localhost:3000
```

Also set `JWT_SECRET` in `.env.local`. It must match the backend's `JwtSecret` parameter or every API call returns 401.

```bash
yarn test     # Jest
yarn lint
yarn build
cargo test    # run inside a backend service directory
```

## Deploying

**Frontend.** Vercel deploys `main` automatically.

**Backend.** You need Rust 1.85.0, [cargo-lambda](https://www.cargo-lambda.info/), and the AWS and SAM CLIs. Build every service:

```bash
cd backend
for s in account-service ai-service analytics-service authorizer entry-service \
         gamification-service prompts-service settings-service; do
  (cd "$s" && CARGO_TARGET_DIR="$PWD/../target" \
    cargo lambda build --release --arm64 --locked --lambda-dir "$PWD/target/lambda")
done
```

Then create a change set, read it, and execute it:

```bash
sam deploy --template-file infrastructure/template.yaml \
  --stack-name reflekt-journal-dev --region us-east-1 \
  --capabilities CAPABILITY_IAM --resolve-s3 \
  --parameter-overrides Stage=dev --no-execute-changeset

aws cloudformation execute-change-set --change-set-name <arn> --region us-east-1
```

The first deploy also needs `JwtSecret=...` and `AnthropicApiKey=...` in `--parameter-overrides`. Later deploys reuse them. The stack named `reflekt-journal-dev` is the production one.

> **Do not use `backend/scripts/deploy-stack.sh` against a live stack.** Without `-j` it generates a new JWT secret, which signs everyone out of the API, and its failure path deletes the stack along with its data.

Do not use `sam build`; it does not work with this layout.

### Cross-compiling problems

- `can't find crate for 'core'`: a Homebrew `cargo` is shadowing rustup. Put the 1.85.0 toolchain's `bin` directory first on `PATH`.
- Archive errors on macOS: point `AR_aarch64_unknown_linux_gnu` and `RANLIB_aarch64_unknown_linux_gnu` at small wrapper scripts that call `zig ar` and `zig ranlib`.

## Repository layout

```
frontend/    Next.js app
backend/     One directory per Rust service, plus common/ and infrastructure/
docs/        Setup and API notes
```

## Known limitations

- Some screens fall back to built-in sample content when the API is unreachable, and the AI Insights overview page (`/ai-insights`) still shows sample data. Insights on individual entries are real.
- The Rewards page works its figures out from your entries. The gamification service records rewards too, but its rules differ, so its records are not shown yet.
- Nothing sells or assigns the paid generation tiers yet.
- AI analysis of saved entries has no daily cap.
- The database initialisation function still runs on Node.js 18.

## Author

Eric Gitangu · [developer.ericgitangu.com](https://developer.ericgitangu.com)

## License

[MIT](LICENSE)
