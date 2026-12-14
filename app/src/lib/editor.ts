import { autocompletion, closeBrackets } from '@codemirror/autocomplete';
import { defaultKeymap, history, historyKeymap } from '@codemirror/commands';
import { PostgreSQL, sql } from '@codemirror/lang-sql';
import { HighlightStyle, syntaxHighlighting } from '@codemirror/language';
import { EditorState } from '@codemirror/state';
import { EditorView, keymap, lineNumbers } from '@codemirror/view';
import { tags } from '@lezer/highlight';

export interface EditorHandle {
  /** The selection when there is one, otherwise the whole text. */
  sqlToRun(): string;
  focus(): void;
  destroy(): void;
}

export interface EditorOptions {
  doc: string;
  onChange: (text: string) => void;
  onRun: () => void;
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

const theme = EditorView.theme(
  {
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
    '.cm-cursor': { borderLeftColor: 'var(--accent-primary)' },
    '&.cm-focused': { outline: 'none' },
    '.cm-selectionBackground, &.cm-focused .cm-selectionBackground': {
      backgroundColor: 'var(--bg-hover)',
    },
    '.cm-tooltip': {
      backgroundColor: 'var(--bg-raised)',
      border: '1px solid var(--border-subtle)',
    },
  },
  { dark: true },
);

export function createEditor(parent: HTMLElement, options: EditorOptions): EditorHandle {
  const runKeys = [{ key: 'Mod-Enter', run: () => (options.onRun(), true) }];
  const view = new EditorView({
    parent,
    state: EditorState.create({
      doc: options.doc,
      extensions: [
        lineNumbers(),
        history(),
        closeBrackets(),
        autocompletion(),
        sql({ dialect: PostgreSQL }),
        syntaxHighlighting(highlight),
        theme,
        keymap.of([...runKeys, ...defaultKeymap, ...historyKeymap]),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) options.onChange(update.state.doc.toString());
        }),
      ],
    }),
  });
  return {
    sqlToRun() {
      const { from, to } = view.state.selection.main;
      return from === to ? view.state.doc.toString() : view.state.sliceDoc(from, to);
    },
    focus: () => view.focus(),
    destroy: () => view.destroy(),
  };
}
