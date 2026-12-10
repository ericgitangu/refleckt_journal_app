import { NextResponse } from "next/server";
import { getServerSession } from "next-auth/next";
import { authOptions } from "@/lib/auth/auth-options";
import { ApiError } from "@/lib/api";
import { createApiRouteClient } from "@/lib/api/server-client";
import { getBackendToken } from "@/lib/auth/backend-token";
import { safeError } from "@/lib/safe-error";

// Force dynamic rendering for routes using auth
export const dynamic = "force-dynamic";

interface LimitBody {
  code: "daily_limit_reached" | "at_capacity";
  quota?: { resets_at?: string };
}

// The backend's limit replies are written for users, so they are passed on.
// Anything else it sends is not.
function limitReply(status: number, text: string): NextResponse | null {
  let body: LimitBody;
  try {
    body = JSON.parse(text);
  } catch {
    return null;
  }
  if (body?.code !== "daily_limit_reached" && body?.code !== "at_capacity") {
    return null;
  }

  const wait = Math.ceil((Date.parse(body.quota?.resets_at ?? "") - Date.now()) / 1000);
  return NextResponse.json(body, {
    status,
    headers: wait > 0 ? { "Retry-After": String(wait) } : undefined,
  });
}

export async function POST(request: Request) {
  try {
    const session = await getServerSession(authOptions);
    
    // Check authentication
    if (!session || !session.user) {
      return NextResponse.json(
        { error: "Authentication required" },
        { status: 401 }
      );
    }

    // Parse the request body
    let requestBody;
    try {
      requestBody = await request.json();
    } catch (error) {
      return NextResponse.json(
        { error: "Invalid request body" },
        { status: 400 }
      );
    }

    // Validate required fields
    const { category } = requestBody;
    if (!category) {
      return NextResponse.json(
        { error: "Category is required" },
        { status: 400 }
      );
    }

    // Create API client with authentication
    const apiClient = createApiRouteClient((await getBackendToken()) ?? undefined);
    
    // Forward the request to the backend prompts service
    const response = await apiClient.post(
      `/prompts/generate`,
      requestBody
    );

    // Return the generated prompts
    return NextResponse.json(response.data);
  } catch (error) {
    console.error("Error generating prompts:", safeError(error));

    // Handle specific API errors
    if (error instanceof ApiError) {
      const limited = limitReply(error.status, error.message);
      if (limited) {
        return limited;
      }

      if (error.status === 429) {
        return NextResponse.json({ error: "Too many requests" }, { status: 429 });
      }

      if (error.status === 503) {
        return NextResponse.json(
          { error: "AI service temporarily unavailable" },
          { status: 503 }
        );
      }
      
      return NextResponse.json(
        { error: error.message },
        { status: error.status }
      );
    }

    // Default error response
    return NextResponse.json(
      { error: "Failed to generate prompts" },
      { status: 500 }
    );
  }
} 