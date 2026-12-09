import React from "react";
import { render, screen } from "@testing-library/react";
import "@testing-library/jest-dom";
import InsightsPanel from "../components/journal/insights-panel";

describe("InsightsPanel", () => {
  it("renders the insights it is given, as the backend names them", () => {
    render(
      <InsightsPanel
        insights={{
          sentiment: "positive",
          sentiment_score: 0.6,
          keywords: ["walk"],
          suggested_categories: ["Wellness"],
          insights: "A restorative day.",
          reflections: "What helped most?",
          provider: "anthropic",
        }}
      />,
    );
    expect(screen.getByText("Positive")).toBeInTheDocument();
    expect(screen.getByText("(+0.60)")).toBeInTheDocument();
    expect(screen.getByText("walk")).toBeInTheDocument();
    expect(screen.getByText("Wellness")).toBeInTheDocument();
    expect(screen.getByText("A restorative day.")).toBeInTheDocument();
  });

  it("copes with the fields the backend leaves out when they are empty", () => {
    render(<InsightsPanel insights={{ sentiment: "neutral" }} />);
    expect(screen.getByText("Neutral")).toBeInTheDocument();
    expect(screen.queryByText("Keywords")).not.toBeInTheDocument();
  });
});
