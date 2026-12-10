import { HomeContent } from "@/components/home/HomeContent";
import { pageMetadata, SITE_DESCRIPTION, SITE_NAME, SITE_URL } from "@/lib/seo";

export const metadata = pageMetadata({
  title: "Reflekt Journal - Online journal with mood tracking and AI insights",
  absoluteTitle: true,
  description: SITE_DESCRIPTION,
  path: "/",
});

const jsonLd = {
  "@context": "https://schema.org",
  "@type": "WebApplication",
  name: SITE_NAME,
  alternateName: "Reflekt",
  url: `${SITE_URL}/`,
  description: SITE_DESCRIPTION,
  applicationCategory: "LifestyleApplication",
  operatingSystem: "Web",
  image: `${SITE_URL}/opengraph-image.jpg`,
  author: { "@type": "Person", name: "Eric Gitangu" },
};

export default function HomePage() {
  return (
    <>
      <script
        type="application/ld+json"
        // Safe: serialised from the constants above, no user input.
        dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd) }}
      />
      <HomeContent />
    </>
  );
}
