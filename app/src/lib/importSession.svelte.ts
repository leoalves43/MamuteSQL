import type { ImportPreview, ImportRequest, ImportTarget } from './types';

export interface ImportApi {
  importPreview(request: ImportRequest): Promise<ImportPreview>;
  importRun(importId: string, request: ImportRequest): Promise<number>;
  importCancel(importId: string): Promise<void>;
}

type FileOptions = Pick<
  ImportRequest,
  'sheet' | 'delimiter' | 'quote' | 'encoding' | 'has_header' | 'skip_lines'
>;

/**
 * One import dialog: file options, mapping, preview and the run.
 *
 * `const session = new ImportSession(api, target, path, 'pt-BR'); await session.refresh();`
 */
export class ImportSession {
  request: ImportRequest = $state.raw() as unknown as ImportRequest;
  preview = $state.raw<ImportPreview | null>(null);
  error = $state('');
  loading = $state(false);
  /** Id of the import being run; empty when idle. */
  running = $state('');
  imported = $state<number | null>(null);
  private latest = 0;

  constructor(
    private readonly api: ImportApi,
    target: ImportTarget,
    path: string,
    locale: string,
  ) {
    const brazilian = locale === 'pt-BR';
    this.request = {
      ...target,
      path,
      has_header: true,
      skip_lines: 0,
      mapping: null,
      format: {
        date_order: brazilian ? 'day_month_year' : 'iso',
        decimal: brazilian ? ',' : '.',
        null_text: '',
      },
    };
  }

  async refresh(): Promise<void> {
    const ticket = ++this.latest;
    this.loading = true;
    try {
      const preview = await this.api.importPreview(this.request);
      // An older, slower answer must not replace a newer one.
      if (ticket !== this.latest) return;
      this.preview = preview;
      this.error = '';
    } catch (failure) {
      if (ticket !== this.latest) return;
      this.preview = null;
      this.error = String(failure);
    } finally {
      if (ticket === this.latest) this.loading = false;
    }
  }

  /** Changing how the file is read changes its columns, so the mapping starts over. */
  setFile(options: Partial<FileOptions>): Promise<void> {
    this.request = { ...this.request, ...options, mapping: null };
    return this.refresh();
  }

  setFormat(format: Partial<ImportRequest['format']>): Promise<void> {
    this.request = { ...this.request, format: { ...this.request.format, ...format } };
    return this.refresh();
  }

  map(fileColumn: number, target: string): Promise<void> {
    const mapping = [...(this.preview?.mapping ?? [])];
    mapping[fileColumn] = target || null;
    this.request = { ...this.request, mapping };
    return this.refresh();
  }

  get ready(): boolean {
    const preview = this.preview;
    return !!preview && !this.loading && preview.problems.length === 0 && preview.total_rows > 0;
  }

  async run(): Promise<void> {
    if (!this.ready || this.running) return;
    this.running = `import-${Date.now()}`;
    this.error = '';
    try {
      this.imported = await this.api.importRun(this.running, this.request);
    } catch (failure) {
      this.error = String(failure);
    } finally {
      this.running = '';
    }
  }

  async cancel(): Promise<void> {
    if (this.running) await this.api.importCancel(this.running);
  }
}
