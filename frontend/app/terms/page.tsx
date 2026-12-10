import type { Metadata } from "next";
import Link from "next/link";
import {
  ContactLink,
  LEGAL_LINK_CLASS,
  LegalPage,
  type LegalSection,
} from "@/components/legal/legal-page";
import { pageMetadata } from "@/lib/seo";

export const metadata: Metadata = pageMetadata({
  title: "Terms of Service",
  description: "The rules for using Reflekt Journal.",
  path: "/terms",
});

const privacyLink = (
  <Link href="/privacy" className={LEGAL_LINK_CLASS}>
    Privacy Policy
  </Link>
);

const sections: LegalSection[] = [
  {
    id: "agreement",
    title: "The agreement",
    body: (
      <>
        <p>
          These terms are an agreement between you and Eric Gitangu, the
          developer and operator of Reflekt Journal (&ldquo;we&rdquo;). By
          signing in or using the service, you accept them. If you don&rsquo;t,
          please don&rsquo;t use it.
        </p>
        <p>How we handle your data is explained in our {privacyLink}.</p>
      </>
    ),
  },
  {
    id: "service",
    title: "What Reflekt Journal does",
    body: (
      <p>
        Reflekt Journal is an online journal. You can write and organise entries,
        track your mood, get writing prompts, see AI-generated insights and
        statistics, and earn points and achievements for writing.
      </p>
    ),
  },
  {
    id: "accounts",
    title: "Your account",
    body: (
      <ul>
        <li>
          You sign in with Google, and Google&rsquo;s terms apply to your account
          with them.
        </li>
        <li>
          You must be old enough to agree to these terms and to consent to the
          processing of your data where you live. If you aren&rsquo;t, you need a
          parent&rsquo;s or guardian&rsquo;s permission.
        </li>
        <li>
          Keep your sign-in details secure. You are responsible for what happens
          under your account.
        </li>
        <li>
          Tell us at <ContactLink /> if you think someone else has used it.
        </li>
      </ul>
    ),
  },
  {
    id: "your-content",
    title: "Your writing belongs to you",
    body: (
      <>
        <p>You keep all rights to what you write. We claim no ownership of it.</p>
        <p>
          You give us permission to store, copy and process it only as needed to
          run the service for you. That includes sending entry titles and text to
          our AI provider for analysis, as the {privacyLink} describes. The
          permission ends when the content is deleted, apart from the time it
          takes for copies to be removed.
        </p>
        <p>
          You&rsquo;re responsible for what you put in your journal, including
          having the right to include other people&rsquo;s material or personal
          information.
        </p>
      </>
    ),
  },
  {
    id: "ai-features",
    title: "AI features are not medical advice",
    body: (
      <>
        <p>
          Insights, sentiment scores, suggestions and prompts are generated
          automatically. They can be inaccurate, incomplete or a poor fit for
          your situation.
        </p>
        <p>
          <strong>
            Reflekt Journal is not a medical device, therapist or crisis service.
          </strong>{" "}
          Nothing in it is medical, psychological or other professional advice,
          diagnosis or treatment. Don&rsquo;t rely on it for decisions about your
          health or safety; speak to a qualified professional.
        </p>
        <p>
          Nobody monitors your entries for emergencies. If you or someone else
          may be in danger, contact your local emergency number or a crisis line
          now.
        </p>
      </>
    ),
  },
  {
    id: "acceptable-use",
    title: "Acceptable use",
    body: (
      <>
        <p>Please don&rsquo;t:</p>
        <ul>
          <li>break the law, or store or create unlawful content;</li>
          <li>violate other people&rsquo;s privacy or intellectual property;</li>
          <li>
            access, or try to access, another person&rsquo;s account or data;
          </li>
          <li>
            probe, attack, overload or get around the service&rsquo;s security or
            limits;
          </li>
          <li>upload malware;</li>
          <li>
            use automated tools to flood the service, or to farm points and
            achievements;
          </li>
          <li>
            use the AI features in ways our AI providers prohibit, or try to make
            them produce harmful content.
          </li>
        </ul>
        <p>
          If you find a security weakness, tell us privately and give us a chance
          to fix it.
        </p>
      </>
    ),
  },
  {
    id: "rewards",
    title: "Points and achievements",
    body: (
      <p>
        Points, levels, streaks and achievements are there to encourage you to
        write. They have no cash value, can&rsquo;t be exchanged or transferred,
        and may be changed or reset.
      </p>
    ),
  },
  {
    id: "availability",
    title: "Availability and your own copies",
    body: (
      <>
        <p>
          We may change, pause or stop features, or the whole service. If we plan
          to shut it down, we&rsquo;ll try to give you notice and a way to get a
          copy of your entries.
        </p>
        <p>
          The service may have outages, errors or data loss, and we don&rsquo;t
          guarantee backups.{" "}
          <strong>Keep your own copy of anything you can&rsquo;t afford to lose.</strong>
        </p>
        <p>
          The service relies on other companies, including Vercel, Amazon Web
          Services, Google and our AI provider, and problems on their side can
          affect it.
        </p>
      </>
    ),
  },
  {
    id: "our-material",
    title: "Our software and name",
    body: (
      <p>
        Reflekt Journal&rsquo;s source code is available under the MIT License,
        and that licence governs your use of the code. These terms govern your
        use of the hosted service. The licence doesn&rsquo;t give you rights to
        present your own service as ours.
      </p>
    ),
  },
  {
    id: "ending",
    title: "Ending your use",
    body: (
      <>
        <p>
          You can stop using the service at any time. To have your account and
          data erased, follow{" "}
          <Link href="/privacy#deletion" className={LEGAL_LINK_CLASS}>
            the deletion steps in the Privacy Policy
          </Link>
          .
        </p>
        <p>
          We may suspend or close an account that seriously or repeatedly breaks
          these terms, puts the service or other people at risk, or where the law
          requires it. Where we reasonably can, we&rsquo;ll tell you why and let
          you ask for a copy of your data.
        </p>
        <p>
          The sections on your content, disclaimers and liability continue to
          apply after your use ends.
        </p>
      </>
    ),
  },
  {
    id: "disclaimers",
    title: "Disclaimers",
    body: (
      <p>
        To the extent the law allows, the service is provided &ldquo;as is&rdquo;
        and &ldquo;as available&rdquo;, without warranties of any kind, including
        that it will be uninterrupted, error-free, secure or fit for a particular
        purpose, or that AI results will be accurate.
      </p>
    ),
  },
  {
    id: "liability",
    title: "Limits on liability",
    body: (
      <>
        <p>
          To the extent the law allows, we are not liable for indirect or
          consequential loss, loss of data, or loss of profit or opportunity, or
          for decisions made in reliance on AI results.
        </p>
        <p>
          Nothing in these terms limits liability that can&rsquo;t legally be
          limited, such as for fraud, or takes away rights you have under consumer
          or data protection law where you live.
        </p>
      </>
    ),
  },
  {
    id: "changes",
    title: "Changes to these terms",
    body: (
      <p>
        We may update these terms. We&rsquo;ll change the date at the top and make
        significant changes clear in the app or by email before they take effect.
        If you keep using the service after that, the new terms apply. If you
        don&rsquo;t agree, you can stop using it and ask us to delete your data.
      </p>
    ),
  },
  {
    id: "general",
    title: "Disagreements and general points",
    body: (
      <>
        <p>
          If something goes wrong, email us first so we can try to sort it out.
          This doesn&rsquo;t stop you going to a court or regulator that has
          authority where you live.
        </p>
        <p>
          If part of these terms can&rsquo;t be enforced, the rest still applies.
          Not enforcing a term straight away doesn&rsquo;t mean we&rsquo;ve given
          it up.
        </p>
      </>
    ),
  },
  {
    id: "contact",
    title: "Contact",
    body: (
      <p>
        Questions about these terms: <ContactLink />.
      </p>
    ),
  },
];

export default function TermsPage() {
  return (
    <LegalPage
      title="Terms of Service"
      updated={{ iso: "2026-12-10", label: "10 December 2026" }}
      intro={
        <p>
          These are the rules for using Reflekt Journal. We&rsquo;ve kept them
          as plain as we can.
        </p>
      }
      summary={[
        "What you write is yours. We process it only to run the journal for you.",
        "AI insights can be wrong. They are not medical advice, and nobody monitors entries for emergencies.",
        "Don't break the law or try to get into other people's data.",
        "The service comes without guarantees, so keep your own copy of anything important.",
      ]}
      sections={sections}
      related={{ href: "/privacy", label: "Privacy Policy" }}
    />
  );
}
