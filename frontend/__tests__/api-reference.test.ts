/**
 * @jest-environment node
 */
import { describe, expect, it, jest } from "@jest/globals";
import { readFileSync } from "fs";
import path from "path";
import { NextRequest } from "next/dist/server/web/spec-extension/request";
import { middleware } from "../middleware";
import { openApiDocument } from "../lib/openapi";
import { GET as redoc } from "../app/redoc/route";
import { GET as swagger } from "../app/docs/route";

jest.mock("next-auth/jwt", () => ({
  getToken: async () => null,
}));

const template = readFileSync(
  path.join(__dirname, "../../backend/infrastructure/template.yaml"),
  "utf8",
);

const deployed = Array.from(
  template.matchAll(/^\s+Path:\s*(\S+)\s*\n\s+Method:\s*(\S+)/gm),
  ([, route, method]) => `${method.toUpperCase()} ${route}`,
).sort();

describe("API reference", () => {
  it("documents exactly the routes in the CloudFormation template", () => {
    const documented = Object.entries(openApiDocument().paths)
      .flatMap(([route, operations]) =>
        Object.keys(operations).map((m) => `${m.toUpperCase()} ${route}`),
      )
      .sort();

    expect(deployed.length).toBeGreaterThan(0);
    expect(documented).toEqual(deployed);
  });

  it("declares every path parameter", () => {
    for (const [route, operations] of Object.entries(openApiDocument().paths)) {
      const expected = Array.from(route.matchAll(/\{(\w+)\}/g), (m) => m[1]);
      const declared = Object.values(operations) as Array<{
        parameters?: { name: string }[];
      }>;
      for (const { parameters = [] } of declared) {
        expect(parameters.map((p) => p.name)).toEqual(expected);
      }
    }
  });

  it("points at the given API server, or none when it is unknown", () => {
    expect(openApiDocument("https://api.example.test/dev/").servers).toEqual([
      { url: "https://api.example.test/dev" },
    ]);
    expect(openApiDocument().servers).toBeUndefined();
  });

  it.each([
    ["ReDoc", redoc],
    ["Swagger UI", swagger],
  ])("%s loads the spec with integrity-pinned assets", async (_name, get) => {
    const response = get();
    const html = await response.text();

    expect(response.headers.get("content-type")).toContain("text/html");
    expect(html).toContain("/openapi.json");
    const assets = html.match(/<(script|link)[^>]+cdn\.jsdelivr\.net[^>]*>/g);
    expect(assets?.length).toBeGreaterThan(0);
    for (const tag of assets ?? []) expect(tag).toContain('integrity="sha384-');
  });

  it.each(["/redoc", "/docs", "/openapi.json"])(
    "lets signed-out visitors open %s",
    async (route) => {
      const response = await middleware(
        new NextRequest(new URL(route, "https://reflect.ericgitangu.com")),
      );
      expect(response.headers.get("location")).toBeNull();
    },
  );
});
