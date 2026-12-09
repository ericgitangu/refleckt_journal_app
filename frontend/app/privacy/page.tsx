import type { Metadata } from "next";
import Link from "next/link";
import {
  ContactLink,
  ExternalLink,
  LEGAL_LINK_CLASS,
  LegalPage,
  type LegalSection,
} from "@/components/legal/legal-page";

export const metadata: Metadata = {
  title: "Privacy Policy",
  description:
    "What Reflekt Journal collects, how it is used, who processes it, and how to get it deleted.",
};

// Every statement below describes what the code and infrastructure do today.
// If you change data collection, AI processing, processors, storage or deletion,
// update this page and the date.

const sections: LegalSection[] = [
  {
    id: "who-we-are",
    title: "Who we are",
    body: (
      <>
        <p>
          Reflekt Journal is run by Eric Gitangu, its developer. In this policy
          &ldquo;we&rdquo; means him as the operator of the service. We decide
          how your personal data is used (the &ldquo;data controller&rdquo; in
          data protection law).
        </p>
        <p>
          For any privacy question or request, email <ContactLink />.
        </p>
      </>
    ),
  },
  {
    id: "sign-in-data",
    title: "Information from signing in",
    body: (
      <>
        <p>
          You sign in with Google or with Amazon Cognito. We never receive or
          store your Google password.
        </p>
        <h3>Google</h3>
        <p>
          We ask Google for three basic permissions: <code>openid</code>,{" "}
          <code>email</code> and <code>profile</code>. They give us:
        </p>
        <ul>
          <li>your Google account identifier;</li>
          <li>your name;</li>
          <li>your email address;</li>
          <li>your profile picture.</li>
        </ul>
        <p>
          We don&rsquo;t ask for access to your Gmail, Drive, Calendar, contacts
          or any other Google data. We use Google&rsquo;s response only to sign
          you in. We don&rsquo;t keep the access tokens Google issues, and we
          don&rsquo;t ask for access while you&rsquo;re away.
        </p>
        <h3>Amazon Cognito</h3>
        <p>
          If you use Cognito, your account is held in an Amazon Cognito user
          pool. We receive your account identifier, email address and, if your
          account has them, your name and picture. Cognito handles your
          password; the app never sees it.
        </p>
        <h3>How we use it</h3>
        <p>
          We use this information to sign you in, to show who is signed in, and
          to link your journal to your account. Your name, email and picture are
          kept in an encrypted session cookie in your browser. The records in our
          database are linked to your account identifier. Your email address is
          also included in the signed token our website sends to our servers.
          That token is not handed to your browser.
        </p>
        <h3>Google API Services User Data Policy</h3>
        <p>
          Reflekt Journal&rsquo;s use and transfer of information received from
          Google APIs adheres to the{" "}
          <ExternalLink href="https://developers.google.com/terms/api-services-user-data-policy">
            Google API Services User Data Policy
          </ExternalLink>
          , including the Limited Use requirements. We don&rsquo;t use it for
          advertising, sell it, or use it to train AI models, and we don&rsquo;t
          send your Google profile information to our AI provider.
        </p>
        <p>
          You can remove Reflekt Journal&rsquo;s access at any time in your{" "}
          <ExternalLink href="https://myaccount.google.com/connections">
            Google Account connections
          </ExternalLink>
          . That stops future sign-ins through Google but does not delete your
          journal. See <a href="#deletion" className={LEGAL_LINK_CLASS}>Deleting your data</a>.
        </p>
      </>
    ),
  },
  {
    id: "what-we-collect",
    title: "Other information we collect",
    body: (
      <>
        <h3>What you write and choose</h3>
        <ul>
          <li>
            Journal entries: title, text, mood, tags, categories, word count,
            and when they were created and changed.
          </li>
          <li>Categories you create.</li>
          <li>
            Settings, such as theme, display options and reminder preferences.
          </li>
        </ul>
        <h3>What the app creates from it</h3>
        <ul>
          <li>
            AI results for your entries: sentiment and a sentiment score,
            keywords, suggested categories, a short insight and a question to
            reflect on.
          </li>
          <li>Statistics such as mood trends and writing patterns.</li>
          <li>Points, levels, streaks and achievements.</li>
        </ul>
        <h3>Technical information</h3>
        <p>
          Our hosting providers receive your IP address and browser details when
          you connect. Server logs record requests and errors, and can include
          your account identifier. We don&rsquo;t write your email address or
          sign-in tokens to them.
        </p>
        <p>
          The app doesn&rsquo;t ask for your location or payment details.
        </p>
        <h3>Do you have to give it to us?</h3>
        <p>
          No law requires you to. We need your sign-in information to give you an
          account. What you write is up to you.
        </p>
      </>
    ),
  },
  {
    id: "sensitive-information",
    title: "Sensitive information in your journal",
    body: (
      <>
        <p>
          A journal is personal. Your entries and moods may reveal things like
          your physical or mental health, religious or political beliefs, sex
          life or sexual orientation, or ethnic origin. Data protection laws
          treat these as sensitive.
        </p>
        <p>
          We don&rsquo;t ask for any of it. If you write about it, we store it
          and process it, including through the AI analysis described below, only
          to provide the journal to you. We rely on your consent, which you give
          by choosing to include it.
        </p>
        <p>
          If you don&rsquo;t want something processed this way, please leave it
          out. You can withdraw consent at any time by deleting the entry, which
          also deletes the AI results made from it, or by deleting your account.
          Withdrawing doesn&rsquo;t affect processing that already happened.
        </p>
      </>
    ),
  },
  {
    id: "how-we-use",
    title: "How we use your information",
    body: (
      <>
        <p>
          Where the law asks for a legal basis (for example under the GDPR, the
          UK GDPR or Kenya&rsquo;s Data Protection Act), these are ours:
        </p>
        <ul>
          <li>
            <strong>To provide the service you asked for</strong> (our agreement
            with you): signing you in; saving, showing and searching your
            entries; AI insights; writing prompts; statistics; rewards; and
            remembering your settings.
          </li>
          <li>
            <strong>To keep the service working and secure</strong> (our
            legitimate interests): logging errors and requests, fixing faults,
            checking service health and preventing abuse.
          </li>
          <li>
            <strong>To handle sensitive information you write</strong> (your
            consent).
          </li>
          <li>
            <strong>To meet legal duties</strong>, such as answering your privacy
            requests or a lawful order.
          </li>
        </ul>
        <p>
          We don&rsquo;t use your information for advertising, and we don&rsquo;t
          make decisions about you with legal or similarly significant effects by
          automated means.
        </p>
      </>
    ),
  },
  {
    id: "ai-processing",
    title: "AI processing of your entries",
    body: (
      <>
        <p>
          <strong>
            When you save a new entry or edit one, its title and text are sent
            automatically to an outside AI provider
          </strong>{" "}
          to produce the insights described above. The provider is Anthropic or
          OpenAI, depending on how the service is set up.
        </p>
        <p>
          The &ldquo;Show AI Insights&rdquo; setting controls whether you see the
          results. Turning it off does not stop entries being sent.
        </p>
        <p>
          If you ask the app to generate writing prompts, the themes and mood
          chosen for the request are sent to the AI provider.
        </p>
        <p>
          Both providers say that by default they don&rsquo;t use data sent
          through their business APIs to train their models. They keep it for a
          limited time, generally up to 30 days, and longer where needed for
          safety, abuse or legal reasons. See{" "}
          <ExternalLink href="https://privacy.claude.com/en/articles/7996866-how-long-do-you-store-my-organization-s-data">
            Anthropic&rsquo;s retention policy
          </ExternalLink>{" "}
          and{" "}
          <ExternalLink href="https://developers.openai.com/api/docs/guides/your-data">
            OpenAI&rsquo;s data controls
          </ExternalLink>
          .
        </p>
        <p>
          AI results are automated guesses and can be wrong. They are not medical
          or psychological advice.
        </p>
      </>
    ),
  },
  {
    id: "sharing",
    title: "Who processes your data",
    body: (
      <>
        <p>
          We don&rsquo;t sell your personal information or share it for
          advertising. These companies handle it so the service can run:
        </p>
        <ul>
          <li>
            <strong>Vercel</strong> hosts the website and passes your requests to
            our servers.
          </li>
          <li>
            <strong>Amazon Web Services</strong> runs our servers and database,
            moves entries between parts of the system for processing, keeps
            server logs, and provides Cognito sign-in.
          </li>
          <li>
            <strong>Google</strong> provides Google sign-in.
          </li>
          <li>
            <strong>Anthropic or OpenAI</strong> analyses entry text, as
            described above.
          </li>
        </ul>
        <p>
          We may also disclose information if the law requires it, or where it is
          necessary to protect someone&rsquo;s safety or to defend legal claims.
        </p>
      </>
    ),
  },
  {
    id: "transfers",
    title: "Where your data goes",
    body: (
      <p>
        Our servers and database are with Amazon Web Services, primarily in the
        United States. The other companies above also process data in the United
        States and other countries. If you live elsewhere, including in Kenya,
        the UK or the European Economic Area, your data leaves your country and
        may be protected by different laws there. Where the law requires your
        consent for that, particularly for sensitive information, you give it by
        using the service to record that information. Email us if you want to
        know more about the safeguards that apply.
      </p>
    ),
  },
  {
    id: "browser-storage",
    title: "Cookies and browser storage",
    body: (
      <>
        <p>
          We use only what the app needs to work. There are no advertising or
          analytics cookies.
        </p>
        <ul>
          <li>
            <strong>Sign-in cookies.</strong> An encrypted session cookie keeps
            you signed in for up to 30 days. Short-lived security cookies protect
            the sign-in process and remember where to send you afterwards.
          </li>
          <li>
            <strong>Local storage.</strong> Your theme and settings, copies of
            recent AI insights, changes waiting to sync while offline, service
            status information, and whether you dismissed the install prompt.
          </li>
          <li>
            <strong>Offline cache.</strong> Because the app can be installed and
            used offline, your browser may keep copies of pages and recently
            loaded data, which can include journal content.
          </li>
        </ul>
        <p>
          On a shared device, sign out and clear this site&rsquo;s data in your
          browser. Signing out alone may not remove the cached copies.
        </p>
        <p>
          The app doesn&rsquo;t track you across other websites, and no one else
          does so through it, so it behaves the same whether or not your browser
          sends a &ldquo;Do Not Track&rdquo; signal.
        </p>
      </>
    ),
  },
  {
    id: "security",
    title: "How we protect your data",
    body: (
      <>
        <ul>
          <li>Connections to the website and our servers use HTTPS.</li>
          <li>
            Your database records are encrypted at rest by Amazon DynamoDB.
          </li>
          <li>Sign-in is handled by Google or Amazon Cognito.</li>
          <li>
            Requests to our servers need a signed token that expires after 24
            hours, and requests to read, change or delete an entry are checked
            against the account that owns it.
          </li>
        </ul>
        <p>
          <strong>Your journal is not end-to-end encrypted.</strong> The service
          has to read your entries to show, search and analyse them, so the
          operator and the providers above are technically able to access them.
        </p>
        <p>
          No system is completely secure. If a breach puts your data at risk, we
          will tell you and the relevant authority as the law requires. If you
          find a security problem, please email us.
        </p>
      </>
    ),
  },
  {
    id: "retention",
    title: "How long we keep data",
    body: (
      <ul>
        <li>
          <strong>Entries, AI results, categories, settings and rewards</strong>{" "}
          are kept until you or we delete them. They don&rsquo;t expire on their
          own.
        </li>
        <li>
          <strong>Deleting an entry</strong> removes the entry and the AI results
          made from it. Points you earned for writing it stay on your account.
        </li>
        <li>
          <strong>Server logs</strong> don&rsquo;t yet have a fixed deletion
          schedule, and deleting your account does not remove them. Logs written
          before 10 December 2026 may include your email address.
        </li>
        <li>
          <strong>Your sign-in session</strong> lasts up to 30 days.
        </li>
        <li>
          <strong>Data in your browser</strong> stays until you clear it.
        </li>
      </ul>
    ),
  },
  {
    id: "deletion",
    title: "Deleting your data",
    body: (
      <>
        <p>
          You can delete individual entries, or your whole account, in the app at
          any time. To delete your account:
        </p>
        <ol>
          <li>Sign in, open Settings and go to the Account tab.</li>
          <li>Choose Delete Account.</li>
          <li>Type your email address to confirm.</li>
        </ol>
        <p>
          This permanently erases your entries, AI results, categories, settings
          and rewards records from our database, and your Cognito account if you
          have one. It happens straight away and can&rsquo;t be undone. If any
          part of it fails, the app tells you the account was not fully deleted,
          and you can safely try again.
        </p>
        <p>
          If you can&rsquo;t sign in, or deletion keeps failing, email{" "}
          <ContactLink subject="Delete my Reflekt Journal data" /> from the
          address you sign in with. We confirm the request came from you and
          erase your data within 30 days. If we need longer, or must keep
          something by law, we&rsquo;ll tell you why.
        </p>
        <p>
          Server logs are not removed, and copies already held by our AI provider
          are removed on its own schedule. You can also remove the app from your
          Google Account and clear this site&rsquo;s data in your browser.
        </p>
      </>
    ),
  },
  {
    id: "your-rights",
    title: "Your rights",
    body: (
      <>
        <p>Depending on where you live, you can ask us to:</p>
        <ul>
          <li>tell you what we do with your data and give you a copy of it;</li>
          <li>correct anything wrong (you can edit entries yourself);</li>
          <li>delete your data;</li>
          <li>
            give you your data in a common, machine-readable format, or send it
            to another service;
          </li>
          <li>limit or stop certain processing, or object to it;</li>
          <li>stop processing that relies on your consent.</li>
        </ul>
        <p>
          Email <ContactLink /> from the address you sign in with. There is no
          self-service download yet, so we prepare copies on request. We reply
          within 30 days, or tell you why we need longer where the law allows it.
          There is no charge, and we won&rsquo;t treat you differently for asking.
          Someone you authorise can ask for you; we&rsquo;ll check with you
          first.
        </p>
        <h3>Complaints</h3>
        <p>
          We&rsquo;d like the chance to fix a problem first, but you can complain
          to a regulator at any time:
        </p>
        <ul>
          <li>
            Kenya: the{" "}
            <ExternalLink href="https://www.odpc.go.ke/file-a-complaint">
              Office of the Data Protection Commissioner
            </ExternalLink>
            .
          </li>
          <li>
            UK: the{" "}
            <ExternalLink href="https://ico.org.uk/make-a-complaint/">
              Information Commissioner&rsquo;s Office
            </ExternalLink>
            .
          </li>
          <li>
            European Economic Area: your{" "}
            <ExternalLink href="https://www.edpb.europa.eu/about-edpb/about-edpb/members_en">
              national data protection authority
            </ExternalLink>
            .
          </li>
        </ul>
      </>
    ),
  },
  {
    id: "california",
    title: "California residents",
    body: (
      <>
        <p>
          This section uses the categories in California privacy law. We collect:
        </p>
        <ul>
          <li>
            <strong>Identifiers:</strong> name, email address, account
            identifier, IP address.
          </li>
          <li>
            <strong>Internet activity:</strong> requests and errors in server
            logs.
          </li>
          <li>
            <strong>Content you provide:</strong> journal entries and settings.
          </li>
          <li>
            <strong>Inferences:</strong> sentiment, keywords and insights drawn
            from your entries.
          </li>
          <li>
            <strong>Sensitive personal information:</strong> account sign-in
            details, and anything sensitive you choose to write.
          </li>
        </ul>
        <p>
          It comes from you, your sign-in provider and your browser. We use it
          for the purposes above and disclose it only to the service providers
          listed above. We have not sold or shared it for cross-context
          behavioural advertising, including for anyone under 16, and we use
          sensitive information only to provide the service. You can delete your
          information in Settings, or email us to ask to know, correct or delete
          it.
        </p>
      </>
    ),
  },
  {
    id: "children",
    title: "Children",
    body: (
      <p>
        Reflekt Journal isn&rsquo;t designed for or directed at children. If you
        believe a child has given us personal data without a parent&rsquo;s or
        guardian&rsquo;s permission, email us and we&rsquo;ll delete it.
      </p>
    ),
  },
  {
    id: "changes",
    title: "Changes to this policy",
    body: (
      <p>
        When we change this policy we&rsquo;ll update this page and the date at
        the top, and we&rsquo;ll make significant changes clear in the app or by
        email before they take effect. If we want to use your data, including
        data from Google, for a new purpose, we&rsquo;ll ask you first.
      </p>
    ),
  },
  {
    id: "contact",
    title: "Contact",
    body: (
      <p>
        Eric Gitangu, Reflekt Journal: <ContactLink />. The rules for using the
        service are in the{" "}
        <Link href="/terms" className={LEGAL_LINK_CLASS}>
          Terms of Service
        </Link>
        .
      </p>
    ),
  },
];

export default function PrivacyPage() {
  return (
    <LegalPage
      title="Privacy Policy"
      updated={{ iso: "2026-12-10", label: "10 December 2026" }}
      intro={
        <p>
          This policy explains what Reflekt Journal collects when you sign in and
          write, what happens to it, and how to get it back or have it deleted.
        </p>
      }
      summary={[
        "From Google we get only your account ID, name, email address and profile picture.",
        "When you save or edit an entry, its title and text are sent to an AI provider (Anthropic or OpenAI) for analysis.",
        "We don't sell your data or use advertising or analytics trackers.",
        "Your journal is encrypted at rest, but not end-to-end: we are technically able to read it.",
        <>
          You can{" "}
          <a href="#deletion" className={LEGAL_LINK_CLASS}>
            delete your account and data
          </a>{" "}
          yourself in Settings.
        </>,
      ]}
      sections={sections}
      related={{ href: "/terms", label: "Terms of Service" }}
    />
  );
}
