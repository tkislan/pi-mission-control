import { css } from "@codemirror/lang-css";
import { html } from "@codemirror/lang-html";
import { javascript } from "@codemirror/lang-javascript";
import { json } from "@codemirror/lang-json";
import { markdown } from "@codemirror/lang-markdown";
import { python } from "@codemirror/lang-python";
import { rust } from "@codemirror/lang-rust";
import { sql } from "@codemirror/lang-sql";
import { yaml } from "@codemirror/lang-yaml";
import { LanguageDescription, LanguageSupport, StreamLanguage } from "@codemirror/language";
import { dockerFile } from "@codemirror/legacy-modes/mode/dockerfile";
import { shell } from "@codemirror/legacy-modes/mode/shell";
import { toml } from "@codemirror/legacy-modes/mode/toml";
import { Compartment, EditorState } from "@codemirror/state";
import { oneDark } from "@codemirror/theme-one-dark";
import { EditorView } from "@codemirror/view";
import { basicSetup } from "codemirror";

const legacy = (parser) => new LanguageSupport(StreamLanguage.define(parser));

const languages = [
  { name: "CSS", extensions: ["css"], support: css() },
  { name: "Dockerfile", extensions: ["dockerfile"], filename: /^Dockerfile(\.|$)/, support: legacy(dockerFile) },
  { name: "HTML", extensions: ["html", "htm"], support: html() },
  { name: "JavaScript", extensions: ["js", "mjs", "cjs", "jsx"], support: javascript({ jsx: true }) },
  { name: "JSON", extensions: ["json"], support: json() },
  { name: "Markdown", extensions: ["md", "markdown"], support: markdown() },
  { name: "Python", extensions: ["py"], support: python() },
  { name: "Rust", extensions: ["rs"], support: rust() },
  { name: "Shell", extensions: ["sh", "bash", "zsh"], support: legacy(shell) },
  { name: "SQL", extensions: ["sql"], support: sql() },
  { name: "TOML", extensions: ["toml"], support: legacy(toml) },
  { name: "TSX", extensions: ["tsx"], support: javascript({ jsx: true, typescript: true }) },
  { name: "TypeScript", extensions: ["ts", "mts", "cts"], support: javascript({ typescript: true }) },
  { name: "YAML", extensions: ["yaml", "yml"], support: yaml() },
].map((language) => LanguageDescription.of(language));

const darkMode = matchMedia("(prefers-color-scheme: dark)");
const theme = new Compartment();
const currentTheme = () => (darkMode.matches ? oneDark : []);

let editor;

darkMode.addEventListener("change", () => editor?.dispatch({ effects: theme.reconfigure(currentTheme()) }));

/** Shows `text` read-only in `element`, in the colors for a file called `name`, in place of the file shown before. */
export function open(element, name, text) {
  // The file can be closed while this script is still loading.
  if (!element.isConnected) return;

  // An editor listens to the window until it is destroyed, even after its element is gone.
  editor?.destroy();
  editor = new EditorView({
    parent: element,
    doc: text,
    extensions: [
      basicSetup,
      LanguageDescription.matchFilename(languages, name)?.support ?? [],
      // Before the theme, whose background it replaces with that of the page.
      EditorView.theme({
        "&": { height: "100%", backgroundColor: "transparent" },
        ".cm-gutters": { backgroundColor: "transparent" },
      }),
      theme.of(currentTheme()),
      EditorState.readOnly.of(true),
      EditorView.editable.of(false),
      EditorView.lineWrapping,
      // Text that isn't editable gets no focus by itself, and Ctrl+A would select the whole page.
      EditorView.contentAttributes.of({ "data-testid": "file-text-content", tabindex: "0" }),
    ],
  });
}
