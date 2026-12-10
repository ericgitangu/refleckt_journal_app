import type { Metadata } from "next";

/**
 * Canonical origin. Deliberately not read from the environment: preview and
 * alias deployments must still point search engines at this domain.
 */
export const SITE_URL = "https://reflect.ericgitangu.com";
export const SITE_NAME = "Reflekt Journal";
export const SITE_DESCRIPTION =
  "Reflekt is an online journal. Write and organise entries, track your mood, get writing prompts and see AI-generated insights about what you write.";

export const OG_IMAGE = {
  url: "/opengraph-image.jpg",
  width: 2048,
  height: 2048,
  alt: "Reflekt Journal logo",
};

/**
 * The only pages search engines should index; the sitemap is built from this.
 * Everything else inherits `noindex` from the root layout. A path added here
 * must also be public in middleware.ts and export `pageMetadata`.
 */
export const INDEXABLE_PATHS = ["/", "/signup", "/privacy", "/terms"] as const;

export type IndexablePath = (typeof INDEXABLE_PATHS)[number];

interface PageMetadataInput {
  title: string;
  description: string;
  path: IndexablePath;
  /** Use `title` as is, without the "| Reflekt Journal" suffix. */
  absoluteTitle?: boolean;
}

// Next.js merges metadata shallowly, so a page that sets `openGraph` or
// `twitter` has to supply the whole object, image included.
export function pageMetadata({
  title,
  description,
  path,
  absoluteTitle = false,
}: PageMetadataInput): Metadata {
  const shareTitle = absoluteTitle ? title : `${title} | ${SITE_NAME}`;

  return {
    title: absoluteTitle ? { absolute: title } : title,
    description,
    alternates: { canonical: path },
    robots: { index: true, follow: true },
    openGraph: {
      type: "website",
      locale: "en_US",
      siteName: SITE_NAME,
      url: path,
      title: shareTitle,
      description,
      images: [OG_IMAGE],
    },
    twitter: {
      card: "summary_large_image",
      title: shareTitle,
      description,
      images: [OG_IMAGE.url],
    },
  };
}
