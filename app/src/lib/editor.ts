import { autocompletion, closeBrackets } from '@codemirror/autocomplete';
import {
  defaultKeymap,
  history,
  historyKeymap,
  indentWithTab,
  insertNewlineKeepIndent,
} from '@codemirror/commands';
import { PostgreSQL, sql } from '@codemirror/lang-sql';
import { HighlightStyle, syntaxHighlighting } from '@codemirror/language';
import { Compartment, EditorState } from '@codemirror/state';
import type { Keybindings } from './keymap';
import { EditorView, keymap, lineNumbers } from '@codemirror/view';
import { tags } from '@lezer/highlight';
import type { SqlNamespace } from './sqlSchema';
import { tabOutOfEditor } from './tabOut';

export interface EditorHandle {
  /** The selection when there is one, otherwise the whole text. */
  sqlToRun(): string;
  focus(): void;
  /** Selects [from, to) and scrolls it into view (used by the script explorer). */
  select(from: number, to: number): void;
  /** The whole text, ignoring any selection (what the AI assistant gets as context). */
  text(): string;
  /** Replaces the whole text (an AI suggestion the user chose to insert). */
  setText(text: string): void;
  /** Replaces the tables/columns offered by autocomplete. */
  /** Rebinds run/format without recreating the editor. */
  setKeys(keys: Keybindings): void;
  setSchema(namespace: SqlNamespace): void;
  destroy(): void;
}

export interface EditorOptions {
  doc: string;
  keys: Keybindings;
  onChange: (text: string) => void;
  onRun: () => void;
  onFormat: () => void;
}

const highlight = HighlightStyle.define([
  { tag: tags.keyword, color: 'var(--syntax-keyword)' },
  { tag: [tags.string, tags.special(tags.string)], color: 'var(--syntax-string)' },
  { tag: [tags.number, tags.bool, tags.null], color: 'var(--syntax-number)' },
  { tag: [tags.lineComment, tags.blockComment], color: 'var(--syntax-comment)' },
  {
    tag: [tags.function(tags.variableName), tags.standard(tags.name)],
    color: 'var(--syntax-function)',
  },
  { tag: tags.operator, color: 'var(--syntax-operator)' },
]);

/** Exported for the caret regression test. */
export const editorThemeSpec = {
  '&': { height: '100%', backgroundColor: 'var(--bg-base)', color: 'var(--text-primary)' },
  '.cm-scroller': {
    fontFamily: 'var(--font-code)',
    fontSize: 'var(--size-base)',
    lineHeight: '1.5',
  },
  '.cm-gutters': {
    backgroundColor: 'var(--bg-base)',
    color: 'var(--text-muted)',
    border: 'none',
  },
  '.cm-activeLine, .cm-activeLineGutter': { backgroundColor: 'var(--bg-raised)' },
  // Native caret (no drawSelection): CodeMirror's base theme paints it black, invisible in dark.
  '.cm-content': { caretColor: 'var(--cor-texto)' },
  '&.cm-focused': { outline: 'none' },
  '.cm-selectionBackground, &.cm-focused .cm-selectionBackground': {
    backgroundColor: 'var(--bg-hover)',
  },
  '.cm-tooltip': {
    backgroundColor: 'var(--cor-superficie)',
    color: 'var(--cor-texto)',
    border: '1px solid var(--cor-controle)',
    borderRadius: 'var(--radius-sm)',
    boxShadow: 'var(--sombra)',
  },
  '.cm-tooltip-autocomplete ul li[aria-selected]': {
    backgroundColor: 'var(--cor-destaque-fundo)',
    color: 'var(--cor-texto)',
  },
};

// Colors come from CSS variables, so the base theme must not assume dark.
const theme = EditorView.theme(editorThemeSpec, { dark: false });

/**
 * Tab and Shift-Tab indent and outdent. Without indentWithTab the browser moves focus out of the
 * editor, which made Tab leave the text instead of indenting it.
 */
export const editingKeymap = [
  // Before the defaults: SQL has no indentation rules, so theirs sends Enter back to column 0.
  { key: 'Enter', run: insertNewlineKeepIndent, shift: insertNewlineKeepIndent },
  ...defaultKeymap,
  indentWithTab,
  ...historyKeymap,
];

const TAB_LEAVES_FOR_MS = 2000;

/**
 * Esc, then Tab, leaves the editor. CodeMirror arms this itself only when nothing else used the
 * Esc; an observer also covers the Esc that closed the suggestions or collapsed a selection.
 */
const escapeThenTab = EditorView.domEventObservers({
  keydown: (event, view) => {
    if (event.key === 'Escape') view.setTabFocusMode(TAB_LEAVES_FOR_MS);
  },
});

const sqlLanguage = (schema: SqlNamespace = {}) => sql({ dialect: PostgreSQL, schema });

export function createEditor(parent: HTMLElement, options: EditorOptions): EditorHandle {
  const actionKeys = (keys: Keybindings) =>
    keymap.of([
      { key: keys.run, run: () => (options.onRun(), true) },
      { key: keys.format, run: () => (options.onFormat(), true) },
    ]);
  const language = new Compartment();
  const bindings = new Compartment();
  const view = new EditorView({
    parent,
    state: EditorState.create({
      doc: options.doc,
      extensions: [
        escapeThenTab,
        lineNumbers(),
        history(),
        closeBrackets(),
        autocompletion(),
        language.of(sqlLanguage()),
        syntaxHighlighting(highlight),
        theme,
        bindings.of(actionKeys(options.keys)),
        keymap.of(editingKeymap),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) options.onChange(update.state.doc.toString());
        }),
      ],
    }),
  });
  // On the host, so it runs after CodeMirror had its chance to use the Tab.
  parent.addEventListener('keydown', (event) => tabOutOfEditor(event, parent.parentElement!));
  return {
    sqlToRun() {
      const { from, to } = view.state.selection.main;
      return from === to ? view.state.doc.toString() : view.state.sliceDoc(from, to);
    },
    focus: () => view.focus(),
    select: (from, to) =>
      view.dispatch({ selection: { anchor: from, head: to }, scrollIntoView: true }),
    text: () => view.state.doc.toString(),
    setText: (text) =>
      view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text } }),
    setKeys: (keys) => view.dispatch({ effects: bindings.reconfigure(actionKeys(keys)) }),
    setSchema: (namespace) =>
      view.dispatch({ effects: language.reconfigure(sqlLanguage(namespace)) }),
    destroy: () => view.destroy(),
  };
}
