import type { Metadata } from "next";
import type { ReactNode } from "react";
import "./globals.css";

export const metadata: Metadata = {
  title: "COPIER · Offline clipboard library for Windows",
  description: "Capture, search and reuse everything you copy. Local only, no account.",
  icons: { icon: "/site/icon.svg" },
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <body className="antialiased">{children}</body>
    </html>
  );
}
