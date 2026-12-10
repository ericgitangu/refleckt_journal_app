import React from "react";
import { act, fireEvent, render, screen } from "@testing-library/react";
import "@testing-library/jest-dom";
import { GeneratePrompts } from "../components/prompts/generate-prompts";

const reply = (status: number, body: unknown) =>
  Promise.resolve({ ok: status < 400, status, json: () => Promise.resolve(body) });

describe("GeneratePrompts", () => {
  it("sends the category, themes and mood, and hands a chosen prompt back", async () => {
    const fetchMock = jest.fn(() =>
      reply(200, { prompts: [{ id: "1", text: "What did work teach you?" }] }),
    );
    global.fetch = fetchMock as unknown as typeof fetch;
    const onUse = jest.fn();
    render(<GeneratePrompts category="growth" onUse={onUse} />);

    fireEvent.change(screen.getByLabelText("Themes"), { target: { value: "work, , rest" } });
    fireEvent.change(screen.getByLabelText("Mood"), { target: { value: "hopeful" } });
    fireEvent.click(screen.getByRole("button", { name: "Generate prompts" }));

    expect(await screen.findByText("What did work teach you?")).toBeInTheDocument();
    const [url, init] = fetchMock.mock.calls[0] as unknown as [string, RequestInit];
    expect(url).toBe("/api/prompts/generate");
    expect(JSON.parse(init.body as string)).toEqual({
      category: "growth",
      themes: ["work", "rest"],
      mood: "hopeful",
      count: 3,
    });

    fireEvent.click(screen.getByRole("button", { name: "Write about this" }));
    expect(onUse).toHaveBeenCalledWith("What did work teach you?");
  });

  it("trims an over-long theme to what the backend accepts", async () => {
    const fetchMock = jest.fn(() => reply(200, { prompts: [] }));
    global.fetch = fetchMock as unknown as typeof fetch;
    render(<GeneratePrompts category="growth" onUse={jest.fn()} />);
    fireEvent.change(screen.getByLabelText("Themes"), { target: { value: "a".repeat(80) } });
    fireEvent.click(screen.getByRole("button", { name: "Generate prompts" }));
    await screen.findByRole("button", { name: "Generate prompts" });
    const [, init] = fetchMock.mock.calls[0] as unknown as [string, RequestInit];
    expect(JSON.parse(init.body as string).themes).toEqual(["a".repeat(60)]);
  });

  it("shows how many generations are left today", async () => {
    global.fetch = jest.fn(() =>
      reply(200, {
        prompts: [{ id: "1", text: "What helped today?" }],
        quota: { tier: "free", limit: 5, remaining: 4, resets_at: "2026-12-11T00:00:00Z" },
      }),
    ) as unknown as typeof fetch;
    render(<GeneratePrompts category="growth" onUse={jest.fn()} />);
    fireEvent.click(screen.getByRole("button", { name: "Generate prompts" }));
    expect(await screen.findByText("4 of 5 left today.")).toBeInTheDocument();
  });

  const limitReached = () =>
    reply(429, {
      code: "daily_limit_reached",
      quota: {
        tier: "free",
        limit: 5,
        remaining: 0,
        resets_at: new Date(Date.now() + 3_600_000).toISOString(),
      },
    });

  it("lets you generate again once the limit resets", async () => {
    jest.useFakeTimers();
    global.fetch = jest.fn(limitReached) as unknown as typeof fetch;
    render(<GeneratePrompts category="growth" onUse={jest.fn()} />);
    fireEvent.click(screen.getByRole("button", { name: "Generate prompts" }));
    await screen.findByRole("status");

    act(() => {
      jest.advanceTimersByTime(3_600_000);
    });

    expect(screen.getByRole("button", { name: "Generate prompts" })).toBeEnabled();
    expect(screen.queryByRole("status")).not.toBeInTheDocument();
    jest.useRealTimers();
  });

  it("explains the daily limit and stops further requests", async () => {
    global.fetch = jest.fn(limitReached) as unknown as typeof fetch;
    render(<GeneratePrompts category="growth" onUse={jest.fn()} />);
    fireEvent.click(screen.getByRole("button", { name: "Generate prompts" }));

    const notice = await screen.findByRole("status");
    expect(notice).toHaveTextContent("You've used all 5 of today's generations.");
    expect(notice).toHaveTextContent("You get 5 more");
    expect(screen.getByRole("button", { name: "Generate prompts" })).toBeDisabled();
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("says generation is full when the shared ceiling is hit", async () => {
    global.fetch = jest.fn(() => reply(503, { code: "at_capacity" })) as unknown as typeof fetch;
    render(<GeneratePrompts category="growth" onUse={jest.fn()} />);
    fireEvent.click(screen.getByRole("button", { name: "Generate prompts" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("full for today");
  });

  it("says what to do when generation fails", async () => {
    global.fetch = jest.fn(() => reply(429, {})) as unknown as typeof fetch;
    render(<GeneratePrompts category="growth" onUse={jest.fn()} />);
    fireEvent.click(screen.getByRole("button", { name: "Generate prompts" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Wait a few seconds");
  });
});
