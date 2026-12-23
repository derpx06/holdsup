import { createRequire } from "node:module";
import { Session } from "node:inspector";
import { fileURLToPath } from "node:url";

/** The paths of all code that this thread has loaded so far. Node.js only tells a debugger about it. */
export function scripts() {
  const session = new Session();
  const found = new Set(Object.keys(createRequire(import.meta.url).cache));
  session.connect();
  session.on("Debugger.scriptParsed", ({ params: { url } }) => found.add(url.startsWith("file:") ? fileURLToPath(url) : url));
  session.post("Debugger.enable");
  session.disconnect();
  return [...found];
}
