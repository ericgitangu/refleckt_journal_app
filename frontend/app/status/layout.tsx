import type { Metadata } from "next";

// The status page is a client component, so its metadata lives here. It stays
// out of search results (noindex is inherited from the root layout).
export const metadata: Metadata = {
  title: "System Status",
  description: "Current health of the Reflekt Journal services.",
};

export default function StatusLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return children;
}
