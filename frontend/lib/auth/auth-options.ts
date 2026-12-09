import type { NextAuthOptions } from "next-auth";
import GoogleProvider from "next-auth/providers/google";
import CognitoProvider from "next-auth/providers/cognito";
import { safeError } from "@/lib/safe-error";

export const authOptions: NextAuthOptions = {
  providers: [
    CognitoProvider({
      clientId: process.env.COGNITO_CLIENT_ID || "",
      clientSecret: process.env.COGNITO_CLIENT_SECRET || "",
      issuer: process.env.COGNITO_ISSUER || "",
    }),
    GoogleProvider({
      clientId: process.env.GOOGLE_ID || "",
      clientSecret: process.env.GOOGLE_SECRET || "",
      authorization: {
        params: {
          prompt: "consent",
          response_type: "code",
        },
      },
    }),
  ],
  pages: {
    signIn: "/login",
    signOut: "/logout",
    error: "/auth/error",
  },
  session: { strategy: "jwt" },
  jwt: { secret: process.env.NEXTAUTH_SECRET },
  callbacks: {
    // Neither the provider's tokens nor the backend token are stored in the
    // session. Server code mints a backend token when it needs one.
    async jwt({ token, account }) {
      if (account) {
        token.provider = account.provider;
      }
      // Sessions created by earlier versions still carry these.
      delete token.accessToken;
      delete token.refreshToken;
      delete token.backendToken;
      delete token.expiresAt;
      return token;
    },
    async session({ session, token }) {
      session.user = {
        ...session.user,
        id: token.sub as string,
      };
      return session;
    },
    async redirect({ url, baseUrl }) {
      // Handle relative URLs
      if (url.startsWith("/")) {
        return `${baseUrl}${url}`;
      }

      // Handle same-origin URLs
      try {
        const urlObj = new URL(url);
        if (urlObj.origin === new URL(baseUrl).origin) {
          return url;
        }

        // Allow additional trusted origins
        const trustedHosts = [
          new URL(baseUrl).host,
          process.env.NEXTAUTH_URL
            ? new URL(process.env.NEXTAUTH_URL).host
            : null,
          process.env.NEXT_PUBLIC_APP_URL
            ? new URL(process.env.NEXT_PUBLIC_APP_URL).host
            : null,
          // Allow both production domains
          "refleckt.vercel.app",
          "reflect.ericgitangu.com",
        ].filter(Boolean) as string[];

        if (trustedHosts.includes(urlObj.host)) {
          return url;
        }
      } catch (e) {
        console.error("Error parsing redirect URL:", safeError(e));
      }

      return baseUrl;
    },
  },
  secret: process.env.NEXTAUTH_SECRET,
};

