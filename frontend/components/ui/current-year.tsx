"use client";

import { useEffect, useState } from "react";
import { getCurrentYear } from "@/lib/date-utils";

/**
 * Renders the visitor's current year.
 *
 * Prerendered HTML carries the year of the build, so the first client render may
 * disagree with it after New Year. `suppressHydrationWarning` silences that, but
 * React then leaves the server text in the DOM. Changing `key` after mount
 * replaces the node, which is what actually puts the new year on screen.
 */
export function CurrentYear() {
  const [mounted, setMounted] = useState(false);

  useEffect(() => {
    setMounted(true);
  }, []);

  return (
    <span key={mounted ? "client" : "server"} suppressHydrationWarning>
      {getCurrentYear()}
    </span>
  );
}
