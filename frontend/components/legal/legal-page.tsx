import Link from "next/link";
import type { ReactNode } from "react";

/** Contact address already published in the site footer and README. */
export const LEGAL_CONTACT_EMAIL = "developer.ericgitangu@gmail.com";

export const LEGAL_LINK_CLASS =
  "font-medium text-primary underline underline-offset-4 decoration-primary/40 hover:decoration-primary rounded-sm focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring dark:text-foreground dark:decoration-primary";

export interface LegalSection {
  /** Used as the anchor, e.g. /privacy#deletion. Keep stable once published. */
  id: string;
  title: string;
  body: ReactNode;
}

interface LegalPageProps {
  title: string;
  updated: { iso: string; label: string };
  intro: ReactNode;
  summary: ReactNode[];
  sections: LegalSection[];
  related: { href: string; label: string };
}

export function ContactLink({ subject }: { subject?: string }) {
  const query = subject ? `?subject=${encodeURIComponent(subject)}` : "";
  return (
    <a
      href={`mailto:${LEGAL_CONTACT_EMAIL}${query}`}
      className={`${LEGAL_LINK_CLASS} break-all`}
    >
      {LEGAL_CONTACT_EMAIL}
    </a>
  );
}

export function ExternalLink({
  href,
  children,
}: {
  href: string;
  children: ReactNode;
}) {
  return (
    <a
      href={href}
      target="_blank"
      rel="noopener noreferrer"
      className={LEGAL_LINK_CLASS}
    >
      {children}
    </a>
  );
}

function Contents({ sections }: { sections: LegalSection[] }) {
  return (
    <ul className="space-y-1">
      {sections.map((section) => (
        <li key={section.id}>
          <a
            href={`#${section.id}`}
            className="block rounded-sm py-1 text-sm text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          >
            {section.title}
          </a>
        </li>
      ))}
    </ul>
  );
}

export function LegalPage({
  title,
  updated,
  intro,
  summary,
  sections,
  related,
}: LegalPageProps) {
  return (
    <div className="container px-4 py-8 sm:px-8 lg:py-12">
      <div className="mx-auto grid max-w-5xl gap-6 lg:grid-cols-[13rem_minmax(0,1fr)] lg:gap-10">
        <nav aria-label="On this page" className="hidden lg:block print:hidden">
          <div className="sticky top-20 max-h-[calc(100vh-6rem)] overflow-y-auto pb-4">
            <p className="mb-2 font-serif text-base font-bold">On this page</p>
            <Contents sections={sections} />
          </div>
        </nav>

        <article className="journal-paper min-w-0 rounded-md px-5 py-7 sm:px-10 sm:py-10 dark:border-white/10">
          <header className="border-b border-black/10 pb-5 dark:border-white/10">
            <h1 className="font-serif text-3xl font-bold tracking-tight sm:text-4xl">
              {title}
            </h1>
            <p className="journal-date mb-0 mt-2">
              Last updated <time dateTime={updated.iso}>{updated.label}</time>
            </p>
          </header>

          <div className="max-w-[68ch]">
            <div className="mt-6 space-y-4 leading-7">{intro}</div>

            <section
              aria-labelledby="in-short"
              className="mt-6 rounded-md bg-[hsl(var(--journal-highlight))] px-5 py-4"
            >
              <h2 id="in-short" className="font-serif text-lg font-bold">
                In short
              </h2>
              <ul className="mt-2 list-disc space-y-1.5 pl-5 text-[0.95rem] leading-7">
                {summary.map((item, index) => (
                  <li key={index}>{item}</li>
                ))}
              </ul>
            </section>

            <details className="mt-6 rounded-md border border-black/10 px-4 py-3 lg:hidden print:hidden dark:border-white/10">
              <summary className="cursor-pointer font-serif font-bold">
                On this page
              </summary>
              <div className="mt-2">
                <Contents sections={sections} />
              </div>
            </details>

            {sections.map((section) => (
              <section
                key={section.id}
                id={section.id}
                aria-labelledby={`${section.id}-heading`}
                className="mt-10 scroll-mt-20 leading-7 [&_h3]:mt-6 [&_h3]:font-serif [&_h3]:text-lg [&_h3]:font-bold [&_li]:mt-2 [&_ol]:mt-3 [&_ol]:list-decimal [&_ol]:pl-5 [&_p]:mt-3 [&_ul]:mt-3 [&_ul]:list-disc [&_ul]:pl-5"
              >
                <h2
                  id={`${section.id}-heading`}
                  className="border-b border-black/10 pb-2 font-serif text-2xl font-bold dark:border-white/10"
                >
                  {section.title}
                </h2>
                {section.body}
              </section>
            ))}

            <p className="mt-10 border-t border-black/10 pt-5 text-sm print:hidden dark:border-white/10">
              Also read our{" "}
              <Link href={related.href} className={LEGAL_LINK_CLASS}>
                {related.label}
              </Link>
              .
            </p>
          </div>
        </article>
      </div>
    </div>
  );
}
