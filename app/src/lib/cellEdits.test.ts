import { describe, expect, it } from 'vitest';
import { CellEdits, type EditBackend } from './cellEdits.svelte';
import { sortRows, type Row } from './gridView';
import type { EditInfo, TableEdits } from './types';

const column = (name: string, key = false) => ({ name, key, editable: !key, insertable: true });
const keyed: EditInfo = {
  schema: 's',
  table: 't',
  columns: [column('id', true), column('nome')],
  indexed_key: true,
  refusal: null,
};

class FakeEditBackend implements EditBackend {
  info = keyed;
  saved: TableEdits[] = [];
  reloads = 0;
  failure = '';
  async describe() {
    return this.info;
  }
  async preview(edits: TableEdits) {
    return edits.rows.map(() => 'update …');
  }
  async save(edits: TableEdits) {
    if (this.failure) throw this.failure;
    this.saved.push(edits);
  }
  async reload() {
    this.reloads += 1;
  }
}

const rows = (): Row[] => [
  ['1', 'ana'],
  ['2', null],
];

async function opened(backend = new FakeEditBackend()) {
  const edits = new CellEdits(backend);
  await edits.open(1);
  return edits;
}

describe('CellEdits', () => {
  it('edits non-key columns and only views key columns and refused results', async () => {
    const edits = new CellEdits(new FakeEditBackend());
    expect(await edits.open(1)).toBe('edit');
    expect(await edits.open(0)).toBe('view');
    const backend = new FakeEditBackend();
    backend.info = { ...keyed, refusal: 'two tables' };
    const refused = new CellEdits(backend);
    expect(await refused.open(1)).toBe('view');
    expect(refused.message).toBe('two tables');
  });

  it('keeps NULL apart from empty text and drops an edit set back to the original', async () => {
    const edits = await opened();
    const [ana, empty] = rows() as [Row, Row];
    edits.set(empty, 1, '');
    expect(edits.count).toBe(1);
    edits.set(empty, 1, null);
    edits.set(ana, 1, null);
    expect(edits.tableEdits().rows).toEqual([
      {
        key: [{ column: 'id', value: '1' }],
        changes: [{ column: 'nome', old: 'ana', new: null }],
      },
    ]);
  });

  it('saves after review, reloads, and keeps the edits when the server refuses', async () => {
    const backend = new FakeEditBackend();
    const edits = await opened(backend);
    const [ana] = rows() as [Row];
    edits.set(ana, 1, 'bia');
    await edits.review();
    expect(edits.statements).toEqual(['update …']);
    expect(backend.saved).toHaveLength(0);
    backend.failure = 'boom';
    await edits.confirm();
    expect([edits.message, edits.count, backend.reloads]).toEqual(['boom', 1, 0]);
    backend.failure = '';
    await edits.confirm();
    expect([edits.count, backend.saved.length, backend.reloads]).toEqual([0, 1, 1]);
  });

  it('asks for key columns on a table without a key and uses the chosen ones', async () => {
    const backend = new FakeEditBackend();
    backend.info = { ...keyed, indexed_key: false, columns: [column('a'), column('b')] };
    const edits = new CellEdits(backend);
    expect(await edits.open(1)).toBe('choose-key');
    edits.chooseKey([0]);
    expect(await edits.open(1)).toBe('edit');
    expect(await edits.open(0)).toBe('view');
    const [row] = rows() as [Row];
    edits.set(row, 1, 'x');
    expect(edits.tableEdits().rows[0]?.key).toEqual([{ column: 'a', value: '1' }]);
  });

  it('changes the right row on a sorted view and on the rows of a filtered result', async () => {
    const loaded = rows();
    const sorted = sortRows(loaded, { column: 0, direction: 'desc' });
    expect(sorted[0]).toBe(loaded[1]);
    const edits = await opened();
    edits.set(sorted[0] as Row, 1, 'zoe');
    expect(edits.valueOf(loaded[1] as Row, 1)).toBe('zoe');
    expect(edits.tableEdits().rows[0]?.key).toEqual([{ column: 'id', value: '2' }]);
    edits.discard();
    // A filtered result is a new set of rows: the edit carries that row's own key.
    const filtered: Row[] = [['7', 'eva']];
    edits.set(sortRows(filtered, null)[0] as Row, 1, 'ivo');
    expect(edits.tableEdits().rows[0]?.key).toEqual([{ column: 'id', value: '7' }]);
  });

  it('inserts only the typed columns of a new row, keeping NULL apart from empty', async () => {
    const edits = new CellEdits(new FakeEditBackend());
    await edits.addRow();
    await edits.addRow();
    const [second, first] = edits.added as [Row, Row];
    expect(await edits.open(0, first)).toBe('edit');
    edits.set(first, 1, null);
    edits.set(second, 0, '9');
    edits.set(second, 1, '');
    expect(edits.count).toBe(2);
    expect(edits.tableEdits().inserts).toEqual([
      [
        { column: 'id', value: '9' },
        { column: 'nome', value: '' },
      ],
      [{ column: 'nome', value: null }],
    ]);
  });

  it('duplicates a row with its shown values but not its key', async () => {
    const edits = await opened();
    const [ana] = rows() as [Row];
    edits.set(ana, 1, 'bia');
    await edits.duplicate([ana]);
    expect(edits.tableEdits().inserts).toEqual([[{ column: 'nome', value: 'bia' }]]);
  });

  it('marks rows for deletion, dropping their edits, and lets them be restored', async () => {
    const edits = await opened();
    const [ana, empty] = rows() as [Row, Row];
    edits.set(ana, 1, 'bia');
    await edits.addRow();
    await edits.remove([ana, empty, edits.added[0] as Row]);
    expect([edits.count, edits.added.length]).toEqual([2, 0]);
    expect(await edits.open(1, ana)).toBe('view');
    expect(edits.tableEdits().rows).toEqual([]);
    expect(edits.tableEdits().deletes[0]).toEqual({
      key: [{ column: 'id', value: '1' }],
      olds: [{ column: 'nome', value: 'ana' }],
    });
    edits.restore([ana]);
    expect(edits.tableEdits().deletes).toHaveLength(1);
    edits.discard();
    expect(edits.count).toBe(0);
  });

  it('needs chosen key columns to delete from a table without one, but not to insert', async () => {
    const backend = new FakeEditBackend();
    backend.info = { ...keyed, indexed_key: false, columns: [column('a'), column('b')] };
    const edits = new CellEdits(backend);
    expect(await edits.addRow()).toBe(true);
    const [row] = rows() as [Row];
    expect(await edits.remove([row])).toBe('choose-key');
    edits.chooseKey([0]);
    expect(await edits.remove([row])).toBe('done');
  });

  it('adds no row to a refused result and reports what was inserted', async () => {
    const backend = new FakeEditBackend();
    backend.info = { ...keyed, refusal: 'two tables' };
    const refused = new CellEdits(backend);
    expect([await refused.addRow(), refused.count]).toEqual([false, 0]);
    const edits = new CellEdits(new FakeEditBackend());
    await edits.addRow();
    await edits.confirm();
    expect([edits.inserted, edits.count]).toEqual([1, 0]);
  });

  it('tells the owner when edits start and stop waiting', async () => {
    const seen: boolean[] = [];
    const edits = new CellEdits(new FakeEditBackend(), (waiting) => seen.push(waiting));
    const [ana] = rows() as [Row];
    edits.set(ana, 1, 'x');
    edits.discard();
    expect(seen).toEqual([true, false]);
  });
});
