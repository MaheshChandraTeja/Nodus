<script lang="ts">
  import { onMount } from 'svelte';
  import { Link } from 'svelte-routing';
  import Icon from '@/lib/components/common/Icon.svelte';
  import { DB } from '@/lib/api/tauri';
  import ConfirmModal from '@/lib/components/common/ConfirmModal.svelte';
  import { runtime } from '@/lib/runtime';
  import { _ as t } from 'svelte-i18n';
  import { get } from 'svelte/store';

  type RunRow = {
    run_id: string;
    job_id: string;
    job_name?: string | null;
    src_name?: string | null;
    dst_name?: string | null;
    status?: string | null;
    started_at?: string | null;
    finished_at?: string | null;
    receipt_count?: number;
    verified_count?: number;
  };

  let runs: RunRow[] = [];
  let loading = true;
  let error: string | null = null;
  let actionError: string | null = null;

  let confirmClearOpen = false;
  let confirmDeleteOpen = false;
  let deleteTarget: RunRow | null = null;
  let deleteBusy = false;
  let clearBusy = false;

  type ExportTarget =
    | { kind: 'all' }
    | { kind: 'run'; run_id: string };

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

  async function load() {
    loading = true;
    error = null;
    actionError = null;
    try {
      const [rows] = await DB.query<any>(
        `SELECT r.id as run_id,
                r.job_id as job_id,
                r.status as status,
                r.started_at as started_at,
                r.finished_at as finished_at,
                j.name as job_name,
                s.name as src_name,
                d.name as dst_name,
                COUNT(rec.id) as receipt_count,
                COALESCE(SUM(CASE WHEN rec.verified = 1 THEN 1 ELSE 0 END), 0) as verified_count
         FROM runs r
         LEFT JOIN jobs j ON j.id = r.job_id
         LEFT JOIN endpoints s ON s.id = j.source
         LEFT JOIN endpoints d ON d.id = j.destination
         LEFT JOIN receipts rec ON rec.run_id = r.id
         GROUP BY r.id
         ORDER BY COALESCE(r.started_at, r.created_at) DESC`,
        []
      );
      runs = (rows ?? []).map((r: any) => ({
        run_id: String(r.run_id ?? ''),
        job_id: String(r.job_id ?? ''),
        job_name: r.job_name ?? null,
        src_name: r.src_name ?? null,
        dst_name: r.dst_name ?? null,
        status: r.status ?? null,
        started_at: r.started_at ?? null,
        finished_at: r.finished_at ?? null,
        receipt_count: Number(r.receipt_count ?? 0),
        verified_count: Number(r.verified_count ?? 0)
      }));
    } catch (e: any) {
      error = e?.message ?? String(e);
    } finally {
      loading = false;
    }
  }

  function fmt(ts?: string | null): string {
    if (!ts) return '---';
    try {
      return new Date(ts).toLocaleString();
    } catch {
      return ts;
    }
  }

  function statusLabel(s?: string | null): string {
    if (!s) return 'unknown';
    return s.replace(/_/g, ' ');
  }

  function statusClass(s?: string | null): string {
    switch (s) {
      case 'completed':
      case 'completed_dry_run':
        return 'is-success';
      case 'failed':
        return 'is-danger';
      case 'cancelled':
        return 'is-warning';
      case 'running':
        return 'is-info';
      default:
        return 'is-light';
    }
  }

  function checksumStatus(r: RunRow): { labelKey: string; cls: string } {
    const total = r.receipt_count ?? 0;
    const verified = r.verified_count ?? 0;
    if (total <= 0) return { labelKey: 'runs.checksum.not_generated', cls: 'is-light' };
    if (verified >= total) return { labelKey: 'runs.checksum.verified', cls: 'is-success' };
    if (verified === 0) return { labelKey: 'runs.checksum.unverified', cls: 'is-danger' };
    return { labelKey: 'runs.checksum.partial', cls: 'is-warning' };
  }

  function canViewReceipts(r: RunRow): boolean {
    return r.status === 'completed' || r.status === 'completed_dry_run';
  }

  function openDelete(run: RunRow) {
    deleteTarget = run;
    confirmDeleteOpen = true;
  }

  async function confirmDelete() {
    if (!deleteTarget) return;
    deleteBusy = true;
    actionError = null;
    try {
      await DB.query('DELETE FROM runs WHERE id = ?', [deleteTarget.run_id]);
      await load();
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
      await DB.query('DELETE FROM receipts', []);
      await DB.query('DELETE FROM runs', []);
      await load();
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

  function openExportRun(run: RunRow) {
    exportTarget = { kind: 'run', run_id: run.run_id };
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
    const out = [];
    out.push(headers.map((h) => escapeCell(h, sep)).join(sep));
    for (const row of rows) out.push(row.map((v) => escapeCell(v, sep)).join(sep));
    return out.join('\n');
  }

  async function buildExportData(target: ExportTarget, format: ExportFormat): Promise<string> {
    const opt = exportOption(format);
    const baseRows = target.kind === 'all' ? runs : runs.filter((r) => r.run_id === target.run_id);

    const payload = baseRows.map((r) => ({
      run_id: r.run_id,
      job_id: r.job_id,
      job_name: r.job_name ?? '',
      endpoints: `${r.src_name ?? get(t)('common.none')} -> ${r.dst_name ?? get(t)('common.none')}`,
      status: statusLabel(r.status),
      started_at: r.started_at ?? '',
      finished_at: r.finished_at ?? '',
      checksum_status: get(t)(checksumStatus(r).labelKey)
    }));

    if (format === 'json') return JSON.stringify(payload, null, 2);

    return toDelimited(
      [
        get(t)('runs.headers.run_id'),
        get(t)('runs.headers.job'),
        get(t)('runs.headers.job_name'),
        get(t)('runs.headers.endpoints'),
        get(t)('runs.headers.status'),
        get(t)('runs.headers.started'),
        get(t)('runs.headers.finished'),
        get(t)('runs.headers.checksum')
      ],
      payload.map((p) => [
        p.run_id,
        p.job_id,
        p.job_name,
        p.endpoints,
        p.status,
        p.started_at,
        p.finished_at,
        p.checksum_status
      ]),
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
          ? `runs-${new Date().toISOString().slice(0, 10)}`
          : `run-${exportTarget.run_id.slice(0, 8)}`;

      const savePath = await dialog.save({
        title: exportTarget.kind === 'all' ? get(t)('runs.export.dialog_all') : get(t)('runs.export.dialog_single'),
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

  onMount(load);
</script>


<section class="section">
  <div class="container">
    <div class="level">
      <div class="level-left">
        <h1 class="title is-4">{$t('runs.title')}</h1>
      </div>
      <div class="level-right">
        <div class="buttons">
          <button class="button is-small" type="button" on:click={load}>
            <span class="icon"><Icon name="RefreshCcw" size={14} /></span>
            <span>{$t('actions.refresh')}</span>
          </button>
          <button class="button is-small is-danger is-light" type="button" on:click={() => (confirmClearOpen = true)} disabled={!runs.length}>
            <span class="icon"><Icon name="Trash2" size={14} /></span>
            <span>{$t('actions.clear_all')}</span>
          </button>
          <button class="button is-small" type="button" on:click={openExportAll} disabled={!runs.length}>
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
      <progress class="progress is-small is-info" max="100">loading</progress>
    {:else if error}
      <div class="notification is-danger is-light">{error}</div>
    {:else if runs.length === 0}
      <div class="box has-text-centered">
        <p>{$t('runs.empty_title')}</p>
        <p class="is-size-7 has-text-grey mt-2">{$t('runs.empty_body')}</p>
      </div>
    {:else}
      <div class="box">
        <table class="table is-fullwidth is-striped is-hoverable">
          <thead>
            <tr>
              <th>{$t('runs.headers.run_id')}</th>
              <th>{$t('runs.headers.job')}</th>
              <th>{$t('runs.headers.endpoints')}</th>
              <th>{$t('runs.headers.status')}</th>
              <th>{$t('runs.headers.checksum')}</th>
              <th>{$t('runs.headers.started')}</th>
              <th>{$t('runs.headers.finished')}</th>
              <th style="width:260px">{$t('runs.headers.actions')}</th>
            </tr>
          </thead>
          <tbody>
            {#each runs as r (r.run_id)}
              <tr>
                <td><span class="is-family-monospace">{r.run_id}</span></td>
                <td>
                  {#if r.job_name}
                    <strong>{r.job_name}</strong>
                    <div class="is-size-7 has-text-grey"><span class="is-family-monospace">{r.job_id}</span></div>
                  {:else}
                    <span class="is-family-monospace">{r.job_id}</span>
                  {/if}
                </td>
                <td>
                  <span class="tag is-light">{r.src_name ?? $t('common.none')}</span>
                  <span class="mx-1">-></span>
                  <span class="tag is-light">{r.dst_name ?? $t('common.none')}</span>
                </td>
                <td><span class={`tag is-light ${statusClass(r.status)}`}>{statusLabel(r.status)}</span></td>
                <td><span class={`tag is-light ${checksumStatus(r).cls}`}>{$t(checksumStatus(r).labelKey)}</span></td>
                <td>{fmt(r.started_at)}</td>
                <td>{fmt(r.finished_at)}</td>
                <td>
                  <div class="buttons are-small">
                    {#if canViewReceipts(r)}
                      <Link class="button is-light" to={`/receipts?run_id=${encodeURIComponent(r.run_id)}`}>
                        <span class="icon"><Icon name="FileSignature" size={14} /></span>
                        <span>{$t('actions.receipts')}</span>
                      </Link>
                    {/if}
                    <button class="button" type="button" on:click={() => openExportRun(r)}>
                      <span class="icon"><Icon name="Download" size={14} /></span>
                      <span>{$t('actions.export')}</span>
                    </button>
                    <button class="button is-danger is-light" type="button" on:click={() => openDelete(r)}>
                      <span class="icon"><Icon name="Trash2" size={14} /></span>
                      <span>{$t('actions.delete')}</span>
                    </button>
                  </div>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </div>
</section>

<ConfirmModal
  bind:open={confirmClearOpen}
  title={$t('runs.clear_title')}
  message={$t('runs.clear_message')}
  confirmText={$t('actions.clear_all')}
  cancelText={$t('actions.cancel')}
  kind="danger"
  busy={clearBusy}
  on:confirm={confirmClearAll}
/>

<ConfirmModal
  bind:open={confirmDeleteOpen}
  title={$t('runs.delete_title')}
  message={deleteTarget ? `${$t('runs.delete_message')} ${deleteTarget.run_id}.` : $t('runs.delete_message_generic')}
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
  <div class="modal is-active" role="dialog" aria-modal="true" aria-label={$t('runs.export.aria')}>
    <button class="modal-background" type="button" on:click={() => (exportOpen = false)}></button>
    <div class="modal-card" style="max-width: 520px;">
      <header class="modal-card-head">
        <p class="modal-card-title">
          {exportTarget?.kind === 'all' ? $t('runs.export.all_title') : $t('runs.export.single_title')}
        </p>
        <button class="delete" aria-label={$t('actions.close')} on:click={() => (exportOpen = false)} disabled={exportBusy}></button>
      </header>
      <section class="modal-card-body">
        {#if exportTarget?.kind === 'run'}
          <p class="mb-3">{$t('runs.export.run_label')} <code>{exportTarget.run_id}</code></p>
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
        <button class="button" type="button" on:click={() => (exportOpen = false)} disabled={exportBusy}>{$t('actions.cancel')}</button>
        <button class="button is-primary" type="button" on:click={confirmExport} disabled={exportBusy}>
          {exportBusy ? $t('export.exporting') : $t('export.choose_location')}
        </button>
      </footer>
    </div>
  </div>
{/if}
