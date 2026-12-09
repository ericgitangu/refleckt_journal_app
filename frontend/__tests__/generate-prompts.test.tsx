import React from "react";
import { fireEvent, render, screen } from "@testing-library/react";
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

  it("says what to do when generation fails", async () => {
    global.fetch = jest.fn(() => reply(429, {})) as unknown as typeof fetch;
    render(<GeneratePrompts category="growth" onUse={jest.fn()} />);
    fireEvent.click(screen.getByRole("button", { name: "Generate prompts" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Wait a few seconds");
  });
});
