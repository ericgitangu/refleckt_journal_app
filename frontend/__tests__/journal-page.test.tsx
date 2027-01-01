import React from "react";
import { render, screen } from "@testing-library/react";
import "@testing-library/jest-dom";
import JournalPage from "../app/journal/page";

jest.mock("next-auth/react", () => {
  const session = { data: { user: { name: "Test" } }, status: "authenticated" };
  return { useSession: () => session };
});
jest.mock("next/navigation", () => ({ redirect: jest.fn(), useRouter: () => ({ push: jest.fn() }) }));
jest.mock("@/components/gamification", () => ({ PointsBadge: () => null }));

describe("JournalPage", () => {
  it("shows an error with a retry when loading fails", async () => {
    jest.spyOn(console, "error").mockImplementation(() => {});
    global.fetch = jest.fn(() => Promise.resolve({ ok: false, status: 500 })) as unknown as typeof fetch;

    render(<JournalPage />);

    expect(await screen.findByText("Failed to load journal entries")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /retry|try again/i })).toBeInTheDocument();
  });
});
