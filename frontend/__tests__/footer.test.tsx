/**
 * @jest-environment jsdom
 */
import { describe, expect, it, jest } from "@jest/globals";
import { render, screen } from "@testing-library/react";
import React from "react";
import { Footer } from "../components/ui/footer";

jest.mock("@/components/status/StatusIndicator", () => ({
  LiveStatusIndicator: () => null,
}));

describe("Footer", () => {
  it.each([
    ["API docs", "/redoc"],
    ["Source", "https://github.com/ericgitangu/refleckt_journal_app"],
    ["Privacy", "/privacy"],
    ["Terms", "/terms"],
  ])("links %s to %s", (name, href) => {
    render(<Footer />);
    expect(screen.getByRole("link", { name }).getAttribute("href")).toBe(href);
  });
});
