import hljs from "highlight.js/lib/core";
import bash from "highlight.js/lib/languages/bash";
import cpp from "highlight.js/lib/languages/cpp";
import csharp from "highlight.js/lib/languages/csharp";
import css from "highlight.js/lib/languages/css";
import go from "highlight.js/lib/languages/go";
import java from "highlight.js/lib/languages/java";
import javascript from "highlight.js/lib/languages/javascript";
import json from "highlight.js/lib/languages/json";
import python from "highlight.js/lib/languages/python";
import rust from "highlight.js/lib/languages/rust";
import sql from "highlight.js/lib/languages/sql";
import typescript from "highlight.js/lib/languages/typescript";
import xml from "highlight.js/lib/languages/xml";

for (const [name, lang] of Object.entries({ bash, cpp, csharp, css, go, java, javascript, json, python, rust, sql, typescript, xml }))
  hljs.registerLanguage(name, lang);

const escape = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

/** Returns HTML that is safe to inject: highlight.js and `escape` both escape the source. */
export function highlight(code: string, language: string | null): string {
  if (language && hljs.getLanguage(language) && code.length < 60_000) return hljs.highlight(code, { language }).value;
  return escape(code);
}
