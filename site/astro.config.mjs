import { defineConfig, fontProviders } from "astro/config";

const font = (name, cssVariable, weights) => ({
  name, cssVariable, weights, styles: ["normal"], subsets: ["latin"], provider: fontProviders.google(),
});

export default defineConfig({
  site: "https://derpx06.github.io",
  base: "/holdsup",
  trailingSlash: "always",
  compressHTML: true,
  devToolbar: { enabled: false },
  markdown: { shikiConfig: { theme: "github-dark" } },
  // Downloaded while building and served from the site, so visitors make no request to Google.
  fonts: [
    font("Anton", "--font-poster", [400]),
    font("Instrument Sans", "--font-body", [400, 500, 600]),
    font("JetBrains Mono", "--font-mono", [400, 600]),
  ],
});
