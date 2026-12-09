"use client";

import React, { FormEvent, useState } from "react";
import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

interface GeneratedPrompt {
  id: string;
  text: string;
}

interface GeneratePromptsProps {
  category: string;
  onUse: (text: string) => void;
}

export function GeneratePrompts({ category, onUse }: GeneratePromptsProps) {
  const [themes, setThemes] = useState("");
  const [mood, setMood] = useState("");
  const [prompts, setPrompts] = useState<GeneratedPrompt[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const generate = async (event: FormEvent) => {
    event.preventDefault();
    setLoading(true);
    setError(null);

    try {
      const response = await fetch("/api/prompts/generate", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          category,
          // The backend accepts up to 5 themes of 60 characters each.
          themes: themes
            .split(",")
            .map((t) => t.trim().slice(0, 60))
            .filter(Boolean)
            .slice(0, 5),
          mood: mood.trim() || undefined,
          count: 3,
        }),
      });

      if (response.status === 429) {
        setError("Too many requests. Wait a few seconds and try again.");
        return;
      }
      if (!response.ok) {
        throw new Error(`Request failed with status ${response.status}`);
      }

      const data: { prompts?: GeneratedPrompt[] } = await response.json();
      setPrompts(data.prompts ?? []);
    } catch {
      setError("Couldn't generate prompts. Try again in a moment.");
    } finally {
      setLoading(false);
    }
  };

  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-xl">Generate your own</CardTitle>
        <CardDescription>
          Get three new <span className="lowercase">{category}</span> prompts. What you
          enter here is sent to Anthropic, and the results aren&apos;t saved.
        </CardDescription>
      </CardHeader>
      <CardContent className="space-y-4">
        <form onSubmit={generate} className="flex flex-col gap-3 sm:flex-row sm:items-end">
          <div className="flex-1 space-y-1.5">
            <Label htmlFor="prompt-themes">Themes</Label>
            <Input
              id="prompt-themes"
              placeholder="work, family, rest"
              maxLength={200}
              value={themes}
              onChange={(e) => setThemes(e.target.value)}
            />
          </div>
          <div className="space-y-1.5 sm:w-48">
            <Label htmlFor="prompt-mood">Mood</Label>
            <Input
              id="prompt-mood"
              placeholder="hopeful"
              maxLength={40}
              value={mood}
              onChange={(e) => setMood(e.target.value)}
            />
          </div>
          <Button type="submit" disabled={loading}>
            {loading ? "Generating..." : "Generate prompts"}
          </Button>
        </form>

        {error && (
          <p role="alert" className="text-sm text-destructive">
            {error}
          </p>
        )}

        {prompts.length > 0 && (
          <ul className="divide-y rounded-md border">
            {prompts.map((prompt) => (
              <li
                key={prompt.id}
                className="flex flex-col gap-2 p-3 sm:flex-row sm:items-center sm:justify-between"
              >
                <p className="leading-relaxed">{prompt.text}</p>
                <Button
                  size="sm"
                  variant="outline"
                  className="shrink-0 self-start sm:self-auto"
                  onClick={() => onUse(prompt.text)}
                >
                  Write about this
                </Button>
              </li>
            ))}
          </ul>
        )}
      </CardContent>
    </Card>
  );
}
