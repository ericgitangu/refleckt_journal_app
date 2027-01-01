import React from "react";
import { render, screen } from "@testing-library/react";
import "@testing-library/jest-dom";
import JournalPage from "../app/journal/page";

const sampleEntry = {
  id: "sample",
  title: "A sample entry",
  content: "Not written by this user",
  createdAt: "2023-03-01T00:00:00Z",
};

jest.mock("next-auth/react", () => {
  const session = { data: { user: { name: "Test" } }, status: "authenticated" };
  return { useSession: () => session };
});
jest.mock("next/navigation", () => ({ redirect: jest.fn(), useRouter: () => ({ push: jest.fn() }) }));
jest.mock("@/components/gamification", () => ({ PointsBadge: () => null }));
// Sample data is still available over tRPC. The journal must never show it.
jest.mock("@/app/hooks/useTRPC", () => {
  const refetch = () => Promise.resolve({ data: [sampleEntry] });
  const query = { data: undefined, refetch };
  return { trpc: { getJournalEntries: { useQuery: () => query } } };
});

describe("JournalPage", () => {
  it("shows an error with a retry, not sample entries, when loading fails", async () => {
    jest.spyOn(console, "error").mockImplementation(() => {});
    global.fetch = jest.fn(() => Promise.resolve({ ok: false, status: 500 })) as unknown as typeof fetch;

    render(<JournalPage />);

    expect(await screen.findByText("Failed to load journal entries")).toBeInTheDocument();
    expect(screen.queryByText("A sample entry")).not.toBeInTheDocument();
  });
});
