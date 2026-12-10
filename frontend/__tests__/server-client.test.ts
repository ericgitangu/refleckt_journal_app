/**
 * @jest-environment node
 */
import { createApiRouteClient } from "@/lib/api/server-client";

const GATEWAY = "https://gateway.example.com/dev";
const STALE = "https://site.example.com";

describe("createApiRouteClient base URL", () => {
  const env = process.env;
  const fetchMock = jest.fn();

  beforeEach(() => {
    process.env = { ...env };
    fetchMock.mockReset();
    fetchMock.mockResolvedValue(new Response("{}", { status: 200 }));
    global.fetch = fetchMock;
  });

  afterAll(() => {
    process.env = env;
  });

  it("prefers NEXT_PUBLIC_API_URL, like the other API routes", async () => {
    process.env.NEXT_PUBLIC_API_URL = GATEWAY;
    process.env.API_BASE_URL = STALE;

    await createApiRouteClient("token").post("/prompts/generate", {});

    expect(fetchMock.mock.calls[0][0]).toBe(`${GATEWAY}/prompts/generate`);
  });

  it("falls back to API_BASE_URL", async () => {
    delete process.env.NEXT_PUBLIC_API_URL;
    process.env.API_BASE_URL = GATEWAY;

    await createApiRouteClient("token").post("/prompts/generate", {});

    expect(fetchMock.mock.calls[0][0]).toBe(`${GATEWAY}/prompts/generate`);
  });
});
