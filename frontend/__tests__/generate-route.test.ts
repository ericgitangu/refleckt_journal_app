/**
 * @jest-environment node
 */
import { POST } from "../app/api/prompts/generate/route";
import { ApiError } from "../lib/api";

const post = jest.fn();

jest.mock("next-auth/next", () => ({
  getServerSession: jest.fn(() => Promise.resolve({ user: { id: "alice" } })),
}));
jest.mock("../lib/auth/auth-options", () => ({ authOptions: {} }));
jest.mock("../lib/auth/backend-token", () => ({
  getBackendToken: jest.fn(() => Promise.resolve("token")),
}));
jest.mock("../lib/api/server-client", () => ({
  createApiRouteClient: () => ({ post }),
}));

const call = () =>
  POST(
    new Request("http://localhost/api/prompts/generate", {
      method: "POST",
      body: JSON.stringify({ category: "growth" }),
    }),
  );

describe("POST /api/prompts/generate", () => {
  beforeEach(() => jest.spyOn(console, "error").mockImplementation(() => {}));
  afterEach(() => jest.restoreAllMocks());

  it("passes the daily limit through with a Retry-After", async () => {
    const resetsAt = new Date(Date.now() + 3_600_000).toISOString();
    const body = {
      error: "You've used all of today's prompt generations.",
      code: "daily_limit_reached",
      quota: { tier: "free", limit: 5, remaining: 0, resets_at: resetsAt },
    };
    post.mockRejectedValueOnce(new ApiError(JSON.stringify(body), 429));

    const response = await call();

    expect(response.status).toBe(429);
    expect(await response.json()).toEqual(body);
    const wait = Number(response.headers.get("retry-after"));
    expect(wait).toBeGreaterThan(3500);
    expect(wait).toBeLessThanOrEqual(3600);
  });

  it("does not forward an unrecognised upstream body", async () => {
    post.mockRejectedValueOnce(new ApiError('{"message":"Too Many Requests"}', 429));

    const response = await call();

    expect(response.status).toBe(429);
    expect(await response.json()).toEqual({ error: "Too many requests" });
  });
});
