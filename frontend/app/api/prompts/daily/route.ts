import { NextResponse } from "next/server";
import { shouldUseMockData } from "@/lib/mock-utils";
import { getBackendToken } from "@/lib/auth/backend-token";
import axios from "axios";
import { safeError } from "@/lib/safe-error";

// Backend API URL
const API_URL = process.env.NEXT_PUBLIC_API_URL || process.env.API_BASE_URL || "";

// Force dynamic rendering for routes using auth
export const dynamic = "force-dynamic";

// GET: Fetch daily prompt
export async function GET() {
  // Mock daily prompt with a thoughtful, engaging question
  const mockDailyPrompt = {
    prompt: {
      id: "daily1",
      text: "Today, pause and notice your surroundings with fresh eyes. What beauty or wonder exists in your everyday environment that you might typically overlook? How does bringing awareness to these details shift your perspective?",
      category: "mindfulness",
      created_at: new Date().toISOString(),
      tags: ["presence", "awareness", "gratitude"],
    },
  };

  // Check if we should use mock data
  if (shouldUseMockData()) {
    console.info("Using mock daily prompt data");
    return NextResponse.json(mockDailyPrompt);
  }

  try {
    // Get auth session for token
    const token = await getBackendToken();
    if (!token) {
      return NextResponse.json({ error: "Unauthorized" }, { status: 401 });
    }

    // Try to get data from real backend
    try {
      const response = await axios.get(`${API_URL}/prompts/daily`, {
        headers: {
          Authorization: `Bearer ${token}`,
          "Content-Type": "application/json",
        },
        timeout: 10000,
      });
      return NextResponse.json(response.data);
    } catch (backendError) {
      // Log the error but don't fail - use mock data instead
      console.warn(
        "Failed to fetch daily prompt from backend, using mock data:",
        safeError(backendError),
      );

      // Return mock data as fallback
      return NextResponse.json(mockDailyPrompt);
    }
  } catch (error) {
    console.error("Daily prompt API error:", safeError(error));
    // Still return the mock prompt as fallback in case of any errors
    return NextResponse.json(mockDailyPrompt);
  }
}
