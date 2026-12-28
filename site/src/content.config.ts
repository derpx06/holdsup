import { defineCollection } from "astro:content";
import { glob } from "astro/loaders";

// The project's own documents, named one by one so that nothing else in the folder gets published.
const docs = defineCollection({
  loader: glob({
    base: "..",
    pattern: [
      "docs/HOW_IT_WORKS.md", "docs/LANGUAGE_SUPPORT.md", "docs/CI.md", "docs/THREAT_MODEL.md", "docs/SOUNDNESS.md",
      "docs/ADDING_A_LANGUAGE.md", "SECURITY.md", "CONTRIBUTING.md", "CHANGELOG.md",
    ],
    generateId: ({ entry }) => entry.split("/").pop()!.replace(".md", "").toLowerCase().replaceAll("_", "-"),
  }),
});

export const collections = { docs };
