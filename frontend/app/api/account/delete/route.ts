import { type NextRequest, NextResponse } from "next/server";
import { getServerSession } from "next-auth/next";
import { authOptions } from "@/lib/auth/auth-options";
import { getBackendToken } from "@/lib/auth/backend-token";

// Force dynamic rendering for routes using auth
export const dynamic = "force-dynamic";

const API_URL =
  process.env.NEXT_PUBLIC_API_URL || process.env.API_BASE_URL || "";

const INCOMPLETE =
  "Your account was not fully deleted. Please try again, or contact support if it keeps failing.";

export async function DELETE(request: NextRequest) {
  const session = await getServerSession(authOptions);
  if (!session?.user?.email) {
    return NextResponse.json(
      { error: "Unauthorized - Please sign in" },
      { status: 401 },
    );
  }

  const body: { confirmEmail?: unknown } | null = await request
    .json()
    .catch(() => null);
  if (body?.confirmEmail !== session.user.email) {
    return NextResponse.json(
      { error: "Email confirmation does not match" },
      { status: 400 },
    );
  }

  const token = await getBackendToken();
  if (!token || !API_URL) {
    console.error("Account deletion unavailable: missing token or API URL");
    return NextResponse.json({ error: INCOMPLETE }, { status: 500 });
  }

  // The backend decides whose data to erase from the token alone. Success is
  // only reported when it confirms that everything is gone.
  try {
    const response = await fetch(`${API_URL.replace(/\/+$/, "")}/account`, {
      method: "DELETE",
      headers: { Authorization: `Bearer ${token}` },
      cache: "no-store",
      signal: AbortSignal.timeout(30_000),
    });
    const result: { success?: unknown } | null = await response
      .json()
      .catch(() => null);

    if (!response.ok || result?.success !== true) {
      console.error(
        `Account deletion failed: backend returned ${response.status}`,
      );
      return NextResponse.json({ error: INCOMPLETE }, { status: 502 });
    }
  } catch {
    console.error("Account deletion failed: backend did not respond");
    return NextResponse.json({ error: INCOMPLETE }, { status: 502 });
  }

  return NextResponse.json({ success: true });
}
