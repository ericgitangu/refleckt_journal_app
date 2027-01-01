/**
 * @jest-environment node
 */
import axios from "axios";
import { GET as getStats } from "../app/api/gamification/route";
import { GET as getAchievements } from "../app/api/gamification/achievements/route";
import { GET as getTransactions } from "../app/api/gamification/transactions/route";

jest.mock("next-auth", () => ({
  getServerSession: jest.fn(() => Promise.resolve({ user: { id: "alice" } })),
}));
jest.mock("../lib/auth/auth-options", () => ({ authOptions: {} }));
jest.mock("../lib/auth/backend-token", () => ({
  getBackendToken: jest.fn(() => Promise.resolve("token")),
}));

const entry = (id: string, day: string) => ({
  id,
  title: "t",
  content: "some words",
  created_at: `${day}T09:00:00Z`,
  updated_at: `${day}T09:00:00Z`,
  user_id: "alice",
});
const entries = [entry("a", "2026-12-01"), entry("b", "2026-12-02")];

// The backend has recorded only part of the history, under its own rules.
const partial: Record<string, unknown> = {
  "/gamification/stats": { points_balance: 15, total_entries: 1 },
  "/gamification/achievements": [{ id: "backend-record", unlocked: true }],
  "/gamification/transactions": [{ id: "backend-record", amount: 10 }],
};

beforeEach(() => {
  jest.spyOn(axios, "get").mockImplementation((url: string) => {
    const path = Object.keys(partial).find((key) => url.includes(key));
    return Promise.resolve({ data: path ? partial[path] : entries });
  });
});

const request = new Request("http://test/api/gamification/transactions");

describe("rewards routes", () => {
  it("count every entry, not just what the backend has recorded", async () => {
    const stats = await (await getStats()).json();
    expect(stats.total_entries).toBe(2);
  });

  it("do not switch to backend achievements or transactions", async () => {
    const achievements = await (await getAchievements()).json();
    const transactions = await (await getTransactions(request)).json();
    const ids = [...achievements, ...transactions].map((item: { id: string }) => item.id);
    expect(ids).toContain("first_entry");
    expect(ids).not.toContain("backend-record");
  });
});
