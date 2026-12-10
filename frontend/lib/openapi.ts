/**
 * OpenAPI description of the backend API. The route list mirrors
 * backend/infrastructure/template.yaml; a test fails if the two differ.
 * Request and response bodies are not described yet.
 */
type Method = "get" | "post" | "put" | "delete";

const ROUTES: ReadonlyArray<[Method, string, string, string]> = [
  ["get", "/entries", "Entries", "List entries"],
  ["post", "/entries", "Entries", "Create an entry"],
  ["get", "/entries/{id}", "Entries", "Get an entry"],
  ["put", "/entries/{id}", "Entries", "Update an entry"],
  ["delete", "/entries/{id}", "Entries", "Delete an entry"],
  ["get", "/entries/search", "Entries", "Search entries"],
  ["get", "/entries/export", "Entries", "Export entries"],
  ["get", "/entries/tags", "Entries", "List tags"],
  ["post", "/entries/suggest-tags", "Entries", "Suggest tags"],
  ["get", "/entries/{id}/insights", "Entries", "Get insights for an entry"],
  ["get", "/settings/categories", "Settings", "List categories"],
  ["post", "/settings/categories", "Settings", "Create a category"],
  ["put", "/settings/categories/{id}", "Settings", "Update a category"],
  ["delete", "/settings/categories/{id}", "Settings", "Delete a category"],
  ["get", "/settings", "Settings", "Get settings"],
  ["put", "/settings", "Settings", "Update settings"],
  ["get", "/analytics", "Analytics", "Get analytics"],
  ["post", "/analytics", "Analytics", "Request analytics"],
  ["get", "/analytics/mood", "Analytics", "Get mood analytics"],
  ["delete", "/account", "Account", "Delete the account and its data"],
  ["get", "/gamification/stats", "Gamification", "Get stats"],
  ["get", "/gamification/transactions", "Gamification", "List transactions"],
  ["get", "/gamification/achievements", "Gamification", "List achievements"],
  ["get", "/prompts", "Prompts", "List prompts"],
  ["get", "/prompts/{id}", "Prompts", "Get a prompt"],
  ["get", "/prompts/daily", "Prompts", "Get daily prompts"],
  ["get", "/prompts/random", "Prompts", "Get a random prompt"],
  ["get", "/prompts/category/{category}", "Prompts", "List prompts by category"],
  ["post", "/prompts/generate", "Prompts", "Generate a prompt with AI"],
  ["post", "/prompts", "Prompts", "Create a prompt"],
  ["put", "/prompts/{id}", "Prompts", "Update a prompt"],
  ["delete", "/prompts/{id}", "Prompts", "Delete a prompt"],
];

interface Operation {
  tags: string[];
  summary: string;
  parameters?: {
    name: string;
    in: "path";
    required: true;
    schema: { type: "string" };
  }[];
  responses: Record<string, { description: string }>;
}

export function openApiDocument(serverUrl?: string) {
  const paths: Record<string, Partial<Record<Method, Operation>>> = {};

  for (const [method, path, tag, summary] of ROUTES) {
    const parameters = Array.from(path.matchAll(/\{(\w+)\}/g), ([, name]) => ({
      name,
      in: "path" as const,
      required: true as const,
      schema: { type: "string" as const },
    }));

    paths[path] = {
      ...paths[path],
      [method]: {
        tags: [tag],
        summary,
        ...(parameters.length > 0 && { parameters }),
        responses: {
          "200": { description: "Success" },
          "401": { description: "Missing or invalid token" },
        },
      },
    };
  }

  return {
    openapi: "3.0.3",
    info: {
      title: "Reflekt Journal API",
      version: "1.0.0",
      description:
        "Backend API for Reflekt Journal. Every route needs a JWT in the Authorization header.",
    },
    ...(serverUrl && {
      servers: [{ url: serverUrl.replace(/\/+$/, "") }],
    }),
    security: [{ bearerAuth: [] }],
    components: {
      securitySchemes: {
        bearerAuth: { type: "http", scheme: "bearer", bearerFormat: "JWT" },
      },
    },
    paths,
  };
}
