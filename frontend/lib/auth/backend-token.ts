import { cookies, headers } from "next/headers";
import { getToken } from "next-auth/jwt";
import { generateBackendToken } from "./jwt";

/**
 * A short-lived token for calling the backend on behalf of the signed-in user.
 *
 * Server only. It is minted from the encrypted session cookie when needed and
 * is never put in the session object, which the browser can read.
 */
export async function getBackendToken(): Promise<string | null> {
  const [headerList, cookieStore] = await Promise.all([headers(), cookies()]);
  const session = await getToken({
    req: {
      headers: Object.fromEntries(headerList),
      cookies: Object.fromEntries(
        cookieStore
          .getAll()
          .map(({ name, value }) => [name, value]),
      ),
      // getToken only reads cookies and headers from the request.
    } as unknown as Parameters<typeof getToken>[0]["req"],
  });

  if (!session?.sub || !session.email) {
    return null;
  }

  try {
    return generateBackendToken({ id: session.sub, email: session.email });
  } catch {
    console.error("Could not create a backend token; check JWT_SECRET");
    return null;
  }
}
