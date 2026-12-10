import { NextResponse } from "next/server";
import { apiRequest, handleApiError } from "@/lib/api-utils";

// Force dynamic rendering for routes using auth
export const dynamic = "force-dynamic";

interface Params {
  id: string;
}

// PUT: Update a category
export async function PUT(request: Request, { params }: { params: Promise<Params> }) {
  const { id } = await params;
  try {
    const body = await request.json();
    const response = await apiRequest(
      `/settings/categories/${id}`,
      "PUT",
      body,
    );
    return NextResponse.json(response.data);
  } catch (error) {
    return handleApiError(error, `Failed to update category ${id}`);
  }
}

// DELETE: Delete a category
export async function DELETE(request: Request, { params }: { params: Promise<Params> }) {
  const { id } = await params;
  try {
    await apiRequest(`/settings/categories/${id}`, "DELETE");
    return new NextResponse(null, { status: 204 });
  } catch (error) {
    return handleApiError(error, `Failed to delete category ${id}`);
  }
}
