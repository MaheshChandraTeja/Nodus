<script lang="ts">
  import { onMount } from 'svelte';
  import { get } from 'svelte/store';
  import { _ as t } from 'svelte-i18n';

  import Icon from '@/lib/components/common/Icon.svelte';
  import { DB } from '@/lib/api/tauri';
  import ConfirmModal from '@/lib/components/common/ConfirmModal.svelte';
  import { runtime } from '@/lib/runtime';

  type ScanRow = {
    scan_id: string;
    job_id: string;
    job_name?: string | null;
    count: number;
    total_size?: number | null;
    created_at?: string | null;
  };

  type ObjectRow = {
    rel: string;
    size: number | null;
    attrs?: string | null;
  };

  let scans: ScanRow[] = [];
  let loading = true;
  let error: string | null = null;
  let actionError: string | null = null;

  let expanded: Record<string, boolean> = {};
  let objects: Record<string, ObjectRow[]> = {};
  let loadingObjects: Record<string, boolean> = {};
  let objectErrors: Record<string, string | null> = {};

  let confirmClearOpen = false;
  let confirmDeleteOpen = false;
  let deleteTarget: ScanRow | null = null;
  let deleteBusy = false;
  let clearBusy = false;

  type ExportTarget =
    | { kind: 'all' }
    | { kind: 'scan'; scan_id: string; job_id: string; created_at?: string | null };

  const exportFormats = [
    { id: 'csv', labelKey: 'export.csv', ext: 'csv', sep: ',' },
    { id: 'tsv', labelKey: 'export.tsv', ext: 'tsv', sep: '\t' },
    { id: 'json', labelKey: 'export.json', ext: 'json', sep: null },
    { id: 'txt', labelKey: 'export.txt', ext: 'txt', sep: '\t' }
  ] as const;
  type ExportFormat = (typeof exportFormats)[number]['id'];

  let exportOpen = false;
  let exportTarget: ExportTarget | null = null;
  let exportFormat: ExportFormat = 'csv';
  let exportBusy = false;
  let exportError: string | null = null;

  async function loadScans() {
    loading = true;
    error = null;
    actionError = null;
    try {
      const [rows] = await DB.query<any>(
        `SELECT s.id as scan_id,
                s.job_id as job_id,
                s.objects_count as count,
                s.created_at as created_at,
                j.name as job_name,
                COALESCE(SUM(so.size), 0) as total_size
         FROM scans s
         LEFT JOIN jobs j ON j.id = s.job_id
         LEFT JOIN scan_objects so ON so.scan_id = s.id
         GROUP BY s.id
         ORDER BY s.created_at DESC`,
        []
      );

      scans = (rows ?? []).map((r: any) => ({
        scan_id: String(r.scan_id ?? ''),
        job_id: String(r.job_id ?? ''),
        job_name: r.job_name ?? null,
        count: Number(r.count ?? 0),
        total_size: r.total_size === null || r.total_size === undefined ? null : Number(r.total_size),
        created_at: r.created_at ?? null
      }));

      
      const prevExpanded = expanded;
      const nextExpanded: Record<string, boolean> = {};
      objects = {};
      loadingObjects = {};
      objectErrors = {};
      for (const s of scans) {
        if (prevExpanded[s.scan_id]) {
          nextExpanded[s.scan_id] = true;
          loadObjects(s.scan_id);
        }
      }
      expanded = nextExpanded;
    } catch (e: any) {
      error = e?.message ?? String(e);
    } finally {
      loading = false;
    }
  }

  async function loadObjects(scanId: string) {
    loadingObjects = { ...loadingObjects, [scanId]: true };
    objectErrors = { ...objectErrors, [scanId]: null };
    try {
      const [rows] = await DB.query<any>(
        `SELECT rel, size, attrs
         FROM scan_objects
         WHERE scan_id = ?
         ORDER BY rel`,
        [scanId]
      );
      objects = {
        ...objects,
        [scanId]: (rows ?? []).map((r: any) => ({
          rel: String(r.rel ?? ''),
          size: r.size === null || r.size === undefined ? null : Number(r.size),
          attrs: r.attrs ?? null
        }))
      };
    } catch (e: any) {
      objectErrors = { ...objectErrors, [scanId]: e?.message ?? String(e) };
    } finally {
      loadingObjects = { ...loadingObjects, [scanId]: false };
    }
  }

  function toggle(scanId: string) {
    const next = !expanded[scanId];
    expanded = { ...expanded, [scanId]: next };
    if (next && !objects[scanId] && !loadingObjects[scanId]) {
      loadObjects(scanId);
    }
  }

  function parseAttrs(raw: unknown): any | null {
    if (!raw) return null;
    if (typeof raw === 'object') return raw;
    if (typeof raw !== 'string') return null;
    try {
      return JSON.parse(raw);
    } catch {
      return null;
    }
  }

  function objectType(row: ObjectRow): string {
    const attrs = parseAttrs(row.attrs);
    const attrType = attrs && (attrs.type ?? attrs.kind ?? attrs.object_type);
    if (typeof attrType === 'string' && attrType.trim().length) return attrType.trim();
    if (row.rel.endsWith('/')) return 'dir';
    if (row.size === null || Number.isNaN(row.size)) return 'unknown';
    return 'file';
  }

  function formatBytes(bytes: number | null): string {
    if (bytes === null || Number.isNaN(bytes)) return '-';
    if (bytes === 0) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
    const i = Math.min(sizes.length - 1, Math.floor(Math.log(bytes) / Math.log(k)));
    const value = bytes / Math.pow(k, i);
    const digits = value < 10 && i > 0 ? 1 : 0;
    return `${value.toFixed(digits)} ${sizes[i]}`;
  }

  function formatDate(ts?: string | null): string {
    if (!ts) return '';
    try {
      return new Date(ts).toLocaleString();
    } catch {
      return ts;
    }
  }

  function idForScan(scanId: string): string {
    return `scan-${scanId.replace(/[^a-zA-Z0-9_-]+/g, '_')}`;
  }

  function openDelete(scan: ScanRow) {
    deleteTarget = scan;
    confirmDeleteOpen = true;
  }

  async function confirmDelete() {
    if (!deleteTarget) return;
    deleteBusy = true;
    actionError = null;
    try {
      await DB.query('DELETE FROM scan_objects WHERE scan_id = ?', [deleteTarget.scan_id]);
      await DB.query('DELETE FROM scans WHERE id = ?', [deleteTarget.scan_id]);
      await loadScans();
    } catch (e: any) {
      actionError = e?.message ?? String(e);
    } finally {
      deleteBusy = false;
      confirmDeleteOpen = false;
      deleteTarget = null;
    }
  }

  async function confirmClearAll() {
    clearBusy = true;
    actionError = null;
    try {
      await DB.query('DELETE FROM scan_objects', []);
      await DB.query('DELETE FROM scans', []);
      await loadScans();
    } catch (e: any) {
      actionError = e?.message ?? String(e);
    } finally {
      clearBusy = false;
      confirmClearOpen = false;
    }
  }

  function openExportAll() {
    exportTarget = { kind: 'all' };
    exportFormat = 'csv';
    exportError = null;
    exportOpen = true;
  }

  function openExportScan(scan: ScanRow) {
    exportTarget = { kind: 'scan', scan_id: scan.scan_id, job_id: scan.job_id, created_at: scan.created_at };
    exportFormat = 'csv';
    exportError = null;
    exportOpen = true;
  }

  function exportOption(format: ExportFormat) {
    return exportFormats.find((f) => f.id === format) ?? exportFormats[0];
  }

  function ensureExt(path: string, ext: string): string {
    const lower = path.toLowerCase();
    if (lower.endsWith(`.${ext}`)) return path;
    return `${path}.${ext}`;
  }

  function escapeCell(value: unknown, sep: string): string {
    const s = value === null || value === undefined ? '' : String(value);
    if (s.includes('"') || s.includes('\n') || s.includes('\r') || s.includes(sep)) {
      return `"${s.replace(/"/g, '""')}"`;
    }
    return s;
  }

  function toDelimited(headers: string[], rows: Array<Array<unknown>>, sep: string): string {
    const out: string[] = [];
    out.push(headers.map((h) => escapeCell(h, sep)).join(sep));
    for (const row of rows) out.push(row.map((v) => escapeCell(v, sep)).join(sep));
    return out.join('\n');
  }

  async function buildExportData(target: ExportTarget, format: ExportFormat): Promise<string> {
    const opt = exportOption(format);

    if (target.kind === 'all') {
      const [rows] = await DB.query<any>(
        `SELECT id as scan_id, job_id, objects_count as count, created_at
         FROM scans
         ORDER BY created_at DESC`,
        []
      );
      const data = (rows ?? []).map((r: any) => ({
        scan_id: String(r.scan_id ?? ''),
        job_id: String(r.job_id ?? ''),
        objects_count: Number(r.count ?? 0),
        created_at: r.created_at ?? ''
      }));

      if (format === 'json') return JSON.stringify(data, null, 2);

      return toDelimited(
        [
          get(t)('scan.export.headers.scan_id'),
          get(t)('scan.export.headers.job_id'),
          get(t)('scan.export.headers.objects'),
          get(t)('scan.export.headers.created_at')
        ],
        data.map((d: any) => [d.scan_id, d.job_id, d.objects_count, d.created_at]),
        opt.sep ?? ','
      );
    }

    const [rows] = await DB.query<any>(
      `SELECT rel, size, attrs
       FROM scan_objects
       WHERE scan_id = ?
       ORDER BY rel`,
      [target.scan_id]
    );

    const objs = (rows ?? []).map((r: any) => ({
      rel: String(r.rel ?? ''),
      size: r.size === null || r.size === undefined ? null : Number(r.size),
      attrs: r.attrs ?? null
    }));

    const payload = objs.map((o: ObjectRow) => ({
      object_name: o.rel,
      object_type: objectType(o),
      size: o.size ?? null
    }));

    if (format === 'json') {
      return JSON.stringify(
        {
          scan_id: target.scan_id,
          job_id: target.job_id,
          created_at: target.created_at ?? null,
          objects: payload
        },
        null,
        2
      );
    }

    return toDelimited(
      [
        get(t)('scan.export.headers.object_name'),
        get(t)('scan.export.headers.object_type'),
        get(t)('scan.export.headers.size')
      ],
      payload.map((p) => [p.object_name, p.object_type, p.size ?? '']),
      opt.sep ?? ','
    );
  }

  async function confirmExport() {
    if (!exportTarget) return;
    exportBusy = true;
    exportError = null;
    try {
      const opt = exportOption(exportFormat);
      const r = await runtime;
      const dialog = (r as any).dialog;
      const fs = (r as any).fs;

      if (!dialog?.save || !fs?.writeTextFile) {
        throw new Error(get(t)('export.tauri_only'));
      }

      const baseName =
        exportTarget.kind === 'all'
          ? `scans-${new Date().toISOString().slice(0, 10)}`
          : `scan-${exportTarget.scan_id.slice(0, 8)}`;

      const savePath = await dialog.save({
        title: exportTarget.kind === 'all' ? get(t)('scan.export.dialog_all') : get(t)('scan.export.dialog_single'),
        defaultPath: `${baseName}.${opt.ext}`,
        filters: [{ name: get(t)(opt.labelKey), extensions: [opt.ext] }]
      });

      if (!savePath) {
        exportBusy = false;
        exportOpen = false;
        return;
      }

      const data = await buildExportData(exportTarget, exportFormat);
      const finalPath = ensureExt(String(savePath), opt.ext);
      await fs.writeTextFile(finalPath, data);
      exportOpen = false;
    } catch (e: any) {
      exportError = e?.message ?? String(e);
    } finally {
      exportBusy = false;
    }
  }

  onMount(loadScans);
</script>

<section class="section scan">
  <div class="container">
    <div class="level">
      <div class="level-left">
        <h1 class="title is-4">{$t('scan.title')}</h1>
      </div>
      <div class="level-right">
        <div class="buttons">
          <button class="button is-small" type="button" on:click={loadScans}>
            <span class="icon"><Icon name="RefreshCcw" size={14} /></span>
            <span>{$t('actions.refresh')}</span>
          </button>
          <button
            class="button is-small is-danger is-light"
            type="button"
            on:click={() => (confirmClearOpen = true)}
            disabled={!scans.length}
          >
            <span class="icon"><Icon name="Trash2" size={14} /></span>
            <span>{$t('actions.clear_all')}</span>
          </button>
          <button class="button is-small" type="button" on:click={openExportAll} disabled={!scans.length}>
            <span class="icon"><Icon name="Download" size={14} /></span>
            <span>{$t('actions.export_all')}</span>
          </button>
        </div>
      </div>
    </div>

    {#if actionError}
      <div class="notification is-danger is-light">{actionError}</div>
    {/if}

    {#if loading}
      <progress class="progress is-small is-info" max="100">{$t('common.loading')}</progress>
    {:else if error}
      <div class="notification is-danger is-light">{error}</div>
    {:else if scans.length === 0}
      <div class="box has-text-centered">
        <p>{$t('scan.empty_title')}</p>
        <p class="is-size-7 has-text-grey mt-2">{$t('scan.empty_body')}</p>
      </div>
    {:else}
      <div class="box scan-list">
        {#each scans as s (s.scan_id)}
          <div class="scan-job">
            <div class="scan-header">
              <button
                class="scan-toggle"
                type="button"
                on:click={() => toggle(s.scan_id)}
                aria-expanded={expanded[s.scan_id] ? 'true' : 'false'}
                aria-controls={idForScan(s.scan_id)}
              >
                <span class="job-id">
                  <span class="job-title">{s.job_name ?? $t('scan.unknown_job')}</span>
                  <span class="job-sub is-family-monospace">
                    {$t('scan.labels.scan_id')}: {s.scan_id}
                  </span>
                </span>

                <span class="job-meta">
                  <span class="tag is-light">
                    {$t('scan.labels.job_id')}:
                    <span class="is-family-monospace">{s.job_id}</span>
                  </span>
                  <span class="tag is-light">
                    {s.count} {$t('scan.labels.objects')}
                  </span>
                  <span class="tag is-light">
                    {$t('scan.labels.size')}: {formatBytes(s.total_size ?? null)}
                  </span>
                  {#if s.created_at}
                    <span class="tag is-light">
                      {$t('scan.labels.scanned')}: {formatDate(s.created_at)}
                    </span>
                  {/if}
                </span>

                <span class="chevron">{expanded[s.scan_id] ? '-' : '+'}</span>
              </button>

              <div class="scan-actions">
                <button class="button is-small" type="button" on:click={() => openExportScan(s)}>
                  <span class="icon"><Icon name="Download" size={14} /></span>
                  <span>{$t('actions.export')}</span>
                </button>
                <button class="button is-small is-danger is-light" type="button" on:click={() => openDelete(s)}>
                  <span class="icon"><Icon name="Trash2" size={14} /></span>
                  <span>{$t('actions.delete')}</span>
                </button>
              </div>
            </div>

            {#if expanded[s.scan_id]}
              <div
                class="scan-panel"
                id={idForScan(s.scan_id)}
                role="region"
                aria-label={$t('scan.objects_region', { values: { id: s.scan_id } })}
              >
                {#if loadingObjects[s.scan_id]}
                  <progress class="progress is-small is-info" max="100">{$t('common.loading')}</progress>
                {:else if objectErrors[s.scan_id]}
                  <div class="notification is-danger is-light">{objectErrors[s.scan_id]}</div>
                {:else if !objects[s.scan_id] || objects[s.scan_id].length === 0}
                  <div class="box is-shadowless">{$t('scan.no_objects')}</div>
                {:else}
                  <div class="table-wrap">
                    <table class="table is-fullwidth is-striped is-hoverable">
                      <thead>
                        <tr>
                          <th>{$t('scan.table.object_name')}</th>
                          <th style="width:160px">{$t('scan.table.object_type')}</th>
                          <th class="has-text-right" style="width:140px">{$t('scan.table.size')}</th>
                        </tr>
                      </thead>
                      <tbody>
                        {#each objects[s.scan_id] as o (o.rel)}
                          <tr>
                            <td class="obj-name"><span class="is-family-monospace">{o.rel}</span></td>
                            <td><span class="tag is-light">{objectType(o)}</span></td>
                            <td class="has-text-right">{formatBytes(o.size)}</td>
                          </tr>
                        {/each}
                      </tbody>
                    </table>
                  </div>
                {/if}
              </div>
            {/if}
          </div>
        {/each}
      </div>
    {/if}
  </div>
</section>

<ConfirmModal
  bind:open={confirmClearOpen}
  title={$t('scan.clear_title')}
  message={$t('scan.clear_message')}
  confirmText={$t('actions.clear_all')}
  cancelText={$t('actions.cancel')}
  kind="danger"
  busy={clearBusy}
  on:confirm={confirmClearAll}
/>

<ConfirmModal
  bind:open={confirmDeleteOpen}
  title={$t('scan.delete_title')}
  message={$t(deleteTarget ? 'scan.delete_message' : 'scan.delete_message_generic', { values: { id: deleteTarget?.scan_id ?? '' } })}
  confirmText={$t('actions.delete')}
  cancelText={$t('actions.cancel')}
  kind="danger"
  busy={deleteBusy}
  on:confirm={confirmDelete}
  on:cancel={() => {
    deleteTarget = null;
  }}
/>

{#if exportOpen}
  <div class="modal is-active" role="dialog" aria-modal="true" aria-label={$t('scan.export.aria')}>
    <button class="modal-background" type="button" on:click={() => (exportOpen = false)}></button>
    <div class="modal-card" style="max-width: 520px;">
      <header class="modal-card-head">
        <p class="modal-card-title">
          {exportTarget?.kind === 'all' ? $t('scan.export.all_title') : $t('scan.export.single_title')}
        </p>
        <button class="delete" aria-label={$t('actions.close')} on:click={() => (exportOpen = false)} disabled={exportBusy}></button>
      </header>
      <section class="modal-card-body">
        {#if exportTarget?.kind === 'scan'}
          <p class="mb-3">{$t('scan.export.scan_label')} <code>{exportTarget.scan_id}</code></p>
        {/if}

        <div class="field">
          <label class="label">{$t('export.file_type')}</label>
          <div class="control">
            <div class="select">
              <select bind:value={exportFormat}>
                {#each exportFormats as fmt}
                  <option value={fmt.id}>{$t(fmt.labelKey)}</option>
                {/each}
              </select>
            </div>
          </div>
        </div>

        {#if exportError}
          <div class="notification is-danger is-light mt-3">{exportError}</div>
        {/if}

        <p class="is-size-7 has-text-grey mt-3">{$t('export.choose_location_hint')}</p>
      </section>
      <footer class="modal-card-foot is-justify-content-flex-end">
        <button class="button" type="button" on:click={() => (exportOpen = false)} disabled={exportBusy}>
          {$t('actions.cancel')}
        </button>
        <button class="button is-primary" type="button" on:click={confirmExport} disabled={exportBusy}>
          {exportBusy ? $t('export.exporting') : $t('export.choose_location')}
        </button>
      </footer>
    </div>
  </div>
{/if}

<style>
  .scan-list {
    padding: 0.25rem 0.5rem;
  }

  .scan-job + .scan-job {
    border-top: 1px solid rgba(255, 255, 255, 0.06);
    margin-top: 0.75rem;
    padding-top: 0.75rem;
  }

  .scan-header {
    display: flex;
    align-items: flex-start;
    gap: 0.5rem;
    flex-wrap: wrap;
  }

  .scan-toggle {
    flex: 1 1 420px;
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.5rem 0.75rem;
    border-radius: 10px;
    border: 1px solid transparent;
    background: transparent;
    color: inherit;
    text-align: left;
    cursor: pointer;
  }

  .scan-toggle:hover {
    background: rgba(255, 255, 255, 0.03);
    border-color: rgba(255, 255, 255, 0.06);
  }

  .scan-toggle:focus-visible {
    outline: 2px solid rgba(78, 140, 255, 0.45);
    outline-offset: 2px;
  }

  .scan-actions {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    flex: 0 0 auto;
  }

  .job-id {
    flex: 1 1 320px;
    min-width: 0;
    word-break: break-all;
  }
  .job-title {
    display: block;
    font-weight: 700;
  }
  .job-sub {
    display: block;
    opacity: 0.7;
    font-size: 0.8rem;
  }

  .job-meta {
    display: flex;
    gap: 0.5rem;
    flex-wrap: wrap;
  }

  .chevron {
    margin-left: auto;
    font-weight: 600;
  }

  .scan-panel {
    padding: 0.5rem 0.75rem 0.75rem 0.75rem;
  }

  .table-wrap {
    max-height: 52vh;
    overflow: auto;
    border-radius: 10px;
    border: 1px solid rgba(255, 255, 255, 0.06);
  }

  .obj-name {
    word-break: break-all;
    white-space: normal;
  }

  :global(html:not(.theme-dark)) .scan-job + .scan-job {
    border-top: 1px solid rgba(15, 23, 42, 0.12);
  }

  :global(html:not(.theme-dark)) .scan-toggle:hover {
    background: #f6f8fb;
    border-color: rgba(15, 23, 42, 0.08);
  }

  :global(html:not(.theme-dark)) .table-wrap {
    border: 1px solid rgba(15, 23, 42, 0.12);
  }
</style>
