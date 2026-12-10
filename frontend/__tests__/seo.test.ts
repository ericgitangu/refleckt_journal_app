/**
 * @jest-environment node
 */
import { describe, expect, it, jest } from "@jest/globals";
import { readFileSync } from "fs";
import path from "path";
import { NextRequest } from "next/dist/server/web/spec-extension/request";
import { middleware } from "../middleware";
import sitemap from "../app/sitemap";
import { pageMetadata, SITE_URL } from "../lib/seo";

// Every request in this file comes from a signed-out visitor.
jest.mock("next-auth/jwt", () => ({
  getToken: async () => null,
}));

const visit = (pathname: string) =>
  middleware(new NextRequest(new URL(pathname, SITE_URL)));

const robots = readFileSync(
  path.join(__dirname, "../public/robots.txt"),
  "utf8",
);
const disallowed = Array.from(robots.matchAll(/^Disallow:\s*(\S+)/gm)).map(
  (match) => match[1],
);

describe("crawler access for a signed-out visitor", () => {
  it.each(["/sitemap.xml", "/robots.txt", "/opengraph-image.jpg"])(
    "serves %s without a login redirect",
    async (pathname) => {
      const response = await visit(pathname);

      expect(response.status).toBe(200);
      expect(response.headers.get("location")).toBeNull();
    },
  );

  it("still sends private pages to login", async () => {
    const response = await visit("/journal");

    expect(response.status).toBe(307);
    expect(response.headers.get("location")).toContain("/login");
  });
});

describe("sitemap", () => {
  const urls = sitemap().map((entry) => entry.url);

  it("lists exactly the indexable public pages on the canonical domain", () => {
    expect(urls).toEqual([
      "https://reflect.ericgitangu.com/",
      "https://reflect.ericgitangu.com/signup",
      "https://reflect.ericgitangu.com/privacy",
      "https://reflect.ericgitangu.com/terms",
    ]);
  });

  it("only lists pages a signed-out visitor can open", async () => {
    for (const url of urls) {
      const response = await visit(new URL(url).pathname);
      expect(response.status).toBe(200);
    }
  });

  it("lists nothing that robots.txt disallows", () => {
    for (const url of urls) {
      const { pathname } = new URL(url);
      expect(disallowed.filter((rule) => pathname.startsWith(rule))).toEqual(
        [],
      );
    }
  });
});

describe("robots.txt", () => {
  it("keeps private pages out and lets crawlers load the app bundle", () => {
    expect(disallowed).toEqual(
      expect.arrayContaining(["/journal", "/settings", "/analytics", "/api/"]),
    );
    expect(disallowed).not.toContain("/_next/");
    expect(robots).toContain(`Sitemap: ${SITE_URL}/sitemap.xml`);
  });
});

describe("pageMetadata", () => {
  it("sets an indexable canonical URL and matching share tags", () => {
    const metadata = pageMetadata({
      title: "Privacy Policy",
      description: "What is collected.",
      path: "/privacy",
    });

    expect(metadata.alternates?.canonical).toBe("/privacy");
    expect(metadata.robots).toEqual({ index: true, follow: true });
    expect(metadata.openGraph).toMatchObject({
      url: "/privacy",
      title: "Privacy Policy | Reflekt Journal",
      description: "What is collected.",
    });
  });
});
