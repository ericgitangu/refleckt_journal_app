#!/bin/bash
#
# Deploy the Reflekt Journal SAM stack safely.
#
# Safety properties (hardening, 2027-01):
#   * NEVER clobbers the NoEcho stack parameters. AnthropicApiKey and JwtSecret
#     are read from the environment (or an env file). On an UPDATE to an existing
#     stack, a missing value ABORTS instead of silently resetting the parameter
#     to its '' default — the old behaviour wiped the Anthropic key and
#     regenerated the JWT secret (logging every user out) on every deploy.
#   * NEVER auto-deletes the stack on failure. CloudFormation rolls an update
#     back on its own; a failed create is left for inspection. DynamoDB data and
#     debugging state survive. Teardown is a separate, explicit action.
#   * Uses SAM's managed deploy bucket (--resolve-s3) instead of creating a new
#     timestamped S3 bucket every run (those were never cleaned up).
#
# NOTE (residual): secret parameters are still passed via --parameter-overrides,
# so they are briefly visible in the deploying host's process list. Acceptable
# for a trusted CI/operator host; move to SSM/SecretsManager-backed parameters
# if that threat model tightens.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=/dev/null
source "$SCRIPT_DIR/utils.sh"

check_command "aws"
check_sam_cli
check_aws_credentials

STACK_NAME="reflekt-journal"
STAGE="dev"
REGION="us-east-1"
ENV_FILE=""
TAGS_INPUT=""
ESTIMATE_COST=false

usage() {
  cat <<'USAGE'
Usage: deploy-stack.sh [-n stack] [-s stage] [-r region] [-E env-file] [-t tags] [-e]
  -n  Stack name (default: reflekt-journal)
  -s  Stage: dev|staging|prod (default: dev)
  -r  AWS region (default: us-east-1)
  -E  Env file to source for ANTHROPIC_API_KEY / JWT_SECRET
      (default: <project-root>/.env.prod when present)
  -t  Extra CloudFormation tags, space-separated Key=Value pairs
  -e  Estimate cost only; do not deploy
Secrets come from the environment (ANTHROPIC_API_KEY, JWT_SECRET) or the env
file; they are never generated on an update and never printed.
USAGE
}

while getopts "n:s:r:E:t:eh" opt; do
  case "$opt" in
    n) STACK_NAME="$OPTARG" ;;
    s) STAGE="$OPTARG" ;;
    r) REGION="$OPTARG" ;;
    E) ENV_FILE="$OPTARG" ;;
    t) TAGS_INPUT="$OPTARG" ;;
    e) ESTIMATE_COST=true ;;
    h) usage; exit 0 ;;
    \?) log_error "Invalid option: -$OPTARG"; usage; exit 1 ;;
  esac
done

validate_stack_name "$STACK_NAME"
validate_aws_region "$REGION"

PROJECT_ROOT=$(get_project_root)
TEMPLATE_PATH="$PROJECT_ROOT/infrastructure/template.yaml"
[ -f "$TEMPLATE_PATH" ] || fail "Template file not found at $TEMPLATE_PATH"

FULL_STACK_NAME="$STACK_NAME-$STAGE"

# Load secrets from an env file when available (explicit -E, else a conventional
# .env.prod at the project root). Values already set in the environment win.
if [ -z "$ENV_FILE" ] && [ -f "$PROJECT_ROOT/.env.prod" ]; then
  ENV_FILE="$PROJECT_ROOT/.env.prod"
fi
if [ -n "$ENV_FILE" ]; then
  [ -f "$ENV_FILE" ] || fail "Env file not found: $ENV_FILE"
  log_info "Sourcing secrets from $ENV_FILE"
  set -a
  # shellcheck source=/dev/null
  source "$ENV_FILE"
  set +a
fi

ANTHROPIC_API_KEY="${ANTHROPIC_API_KEY:-}"
JWT_SECRET="${JWT_SECRET:-}"

# Is this an update to an existing stack?
STACK_EXISTS=false
if aws cloudformation describe-stacks \
  --stack-name "$FULL_STACK_NAME" --region "$REGION" >/dev/null 2>&1; then
  STACK_EXISTS=true
fi

# Guard the NoEcho parameters so a deploy can never silently reset them.
if [ "$STACK_EXISTS" = true ]; then
  [ -n "$JWT_SECRET" ] || fail "Refusing to update $FULL_STACK_NAME: JWT_SECRET is unset. Deploying without it resets the parameter to '' and regenerates it, logging every user out. Supply it via the environment or -E <env-file>."
  [ -n "$ANTHROPIC_API_KEY" ] || fail "Refusing to update $FULL_STACK_NAME: ANTHROPIC_API_KEY is unset. Deploying without it resets the parameter to '' and breaks AI. Supply it via the environment or -E <env-file>."
else
  if [ -z "$JWT_SECRET" ]; then
    JWT_SECRET=$(openssl rand -hex 32)
    log_warning "First deploy: no JWT_SECRET supplied; generated one. Store it securely — later updates must supply the same value."
  fi
fi

# Parameter overrides. Pass AnthropicApiKey only when we have one, so a first
# deploy without it keeps the template default instead of passing ''.
PARAM_OVERRIDES=("Stage=$STAGE" "JwtSecret=$JWT_SECRET")
if [ -n "$ANTHROPIC_API_KEY" ]; then
  PARAM_OVERRIDES+=("AnthropicApiKey=$ANTHROPIC_API_KEY")
fi

# Tags (array so values are never word-split unexpectedly).
TAGS=("Stage=$STAGE" "Project=ReflektJournal" "ManagedBy=deploy-stack.sh")
if [ -n "$TAGS_INPUT" ]; then
  read -ra EXTRA_TAGS <<< "$TAGS_INPUT"
  TAGS+=("${EXTRA_TAGS[@]}")
fi

if [ "$ESTIMATE_COST" = true ]; then
  log_info "Estimating deployment cost..."
  sam estimate-cost --template-file "$TEMPLATE_PATH" --region "$REGION" \
    --parameter-overrides "${PARAM_OVERRIDES[@]}" --output json
  exit 0
fi

log_info "Building application"
sam build --template-file "$TEMPLATE_PATH" || fail "SAM build failed"

log_info "Deploying $FULL_STACK_NAME (stage=$STAGE, region=$REGION, update=$STACK_EXISTS)"
sam deploy \
  --template-file .aws-sam/build/template.yaml \
  --stack-name "$FULL_STACK_NAME" \
  --resolve-s3 \
  --capabilities CAPABILITY_IAM \
  --region "$REGION" \
  --parameter-overrides "${PARAM_OVERRIDES[@]}" \
  --tags "${TAGS[@]}" \
  --no-fail-on-empty-changeset \
  --no-confirm-changeset \
  || fail "SAM deploy failed. Stack left in place for inspection; CloudFormation will have rolled back any update."

log_info "Stack outputs:"
aws cloudformation describe-stacks \
  --stack-name "$FULL_STACK_NAME" --region "$REGION" \
  --query "Stacks[0].Outputs" --output table || log_warning "Could not read stack outputs"

log_success "Deploy complete: $FULL_STACK_NAME"
