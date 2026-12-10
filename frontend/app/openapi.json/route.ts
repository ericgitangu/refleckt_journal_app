import { openApiDocument } from "../../lib/openapi";

export function GET() {
  return Response.json(openApiDocument(process.env.NEXT_PUBLIC_API_URL));
}
