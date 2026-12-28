import { getCollection, type CollectionEntry } from "astro:content";
import { posix } from "node:path";
import { REPO, url } from "./site";

export const DOCS = [
  ["how-it-works", "How it works"], ["language-support", "What each language supports"], ["ci", "holdsup in CI"],
  ["threat-model", "What a proof rests on"], ["soundness", "Every mistake found"], ["adding-a-language", "Adding a language"],
  ["security", "Security"], ["contributing", "Contributing"], ["changelog", "Changes"],
];

export const docs = async () => {
  const all = await getCollection("docs");
  return DOCS.map(([id, title]) => {
    const entry = all.find((e) => e.id === id);
    if (!entry) throw new Error(`no document for ${id}`);
    return { id, title, entry };
  });
};

/** The page's HTML, with links between the documents pointing here and every other file link pointing to GitHub. */
export const html = async (entry: CollectionEntry<"docs">) => {
  const pages = new Map((await docs()).map((d) => [posix.normalize(d.entry.filePath!.replace(/^\.\.\//, "")), url(`/docs/${d.id}/`)]));
  const from = posix.dirname(posix.normalize(entry.filePath!.replace(/^\.\.\//, "")));
  return entry.rendered!.html.replace(/href="([^"]*)"/g, (all, to: string) => {
    if (/^([a-z]+:|#)/i.test(to)) return all;
    const [file, hash] = to.split("#");
    const target = posix.join(from, file);
    const page = pages.get(target);
    return `href="${page ?? `${REPO}/${file.endsWith("/") ? "tree" : "blob"}/main/${target}`}${hash ? `#${hash}` : ""}"`;
  });
};
