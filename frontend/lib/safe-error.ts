import { isAxiosError } from "axios";

/**
 * A one-line description of an error that is safe to log.
 *
 * Never log a caught error object directly on the server: an Axios error
 * carries the request headers (including the bearer token) and bodies, and a
 * JSON parse error quotes the text it failed on.
 */
export function safeError(error: unknown): string {
  if (isAxiosError(error)) {
    const method = error.config?.method?.toUpperCase() ?? "REQUEST";
    const outcome = error.response?.status ?? error.code ?? "no response";
    return `${method} request failed: ${outcome}`;
  }
  if (error instanceof SyntaxError) {
    return "SyntaxError: could not parse input";
  }
  return error instanceof Error
    ? `${error.name}: ${error.message}`
    : "Unknown error";
}
