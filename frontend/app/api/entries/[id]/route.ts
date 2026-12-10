import { NextResponse } from "next/server";
import { apiRequest, handleApiError } from "@/lib/api-utils";

// Force dynamic rendering for routes using auth
export const dynamic = "force-dynamic";

interface Params {
  id: string;
}

// GET: Fetch a specific entry by ID
export async function GET(request: Request, { params }: { params: Promise<Params> }) {
  const { id } = await params;
  try {
    const response = await apiRequest(`/entries/${id}`);
    return NextResponse.json(response.data);
  } catch (error) {
    return handleApiError(error, `Failed to fetch entry ${id}`);
  }
}

// PUT: Update an entry
export async function PUT(request: Request, { params }: { params: Promise<Params> }) {
  const { id } = await params;
  try {
    const body = await request.json();
    const response = await apiRequest(`/entries/${id}`, "PUT", body);
    return NextResponse.json(response.data);
  } catch (error) {
    return handleApiError(error, `Failed to update entry ${id}`);
  }
}

// DELETE: Delete an entry
export async function DELETE(request: Request, { params }: { params: Promise<Params> }) {
  const { id } = await params;
  try {
    await apiRequest(`/entries/${id}`, "DELETE");
    return new NextResponse(null, { status: 204 });
  } catch (error) {
    return handleApiError(error, `Failed to delete entry ${id}`);
  }
}
