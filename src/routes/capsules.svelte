<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from '@/lib/components/common/Icon.svelte';
  import { DB } from '@/lib/api/tauri';
  import { runtime } from '@/lib/runtime';
  import { Link } from 'svelte-routing';
  import ConfirmModal from '@/lib/components/common/ConfirmModal.svelte';
  import { t } from 'svelte-i18n';

  type Row = {
    id: string;
    run_id?: string | null;
    job_name?: string | null;
    merkle_root?: string | null;
    manifest_hash?: string | null;
    path?: string | null;
    verified?: number | boolean | null;
    created_at?: string | null;
  };

  let rows: Row[] = [];
  let loading = true;
  let error: string | null = null;
  let actionError: string | null = null;
  let packedPaths: Record<string, string> = {};
  let busy: Record<string, boolean> = {};
  let confirmClearOpen = false;
  let confirmDeleteOpen = false;
  let deleteTarget: Row | null = null;
  let deleteBusy = false;
  let clearBusy = false;

  async function load() {
    loading = true; error = null;
    try {
      const [res] = await DB.query<any>(
        `SELECT r.id,
                r.run_id,
                r.merkle_root,
                r.manifest_hash,
                r.path,
                r.verified,
                r.created_at,
                j.name as job_name
         FROM receipts r
         LEFT JOIN runs rn ON rn.id = r.run_id
         LEFT JOIN jobs j ON j.id = rn.job_id
         ORDER BY r.created_at DESC`,
        []
      );
      rows = (res ?? []).map((r: any) => ({
        id: String(r.id ?? ''),
        run_id: r.run_id ?? null,
        job_name: r.job_name ?? null,
        merkle_root: r.merkle_root ?? null,
        manifest_hash: r.manifest_hash ?? null,
        path: r.path ?? null,
        verified: r.verified ?? null,
        created_at: r.created_at ?? null,
      }));
    } catch (e: any) {
      error = e?.message ?? String(e);
    } finally {
      loading = false;
    }
  }

  function fmt(ts?: string | null): string {
    if (!ts) return '---';
    try { return new Date(ts).toLocaleString(); } catch { return ts; }
  }

  async function pack(row: Row) {
    if (!row.id) return;
    actionError = null;
    busy = { ...busy, [row.id]: true };
    try {
      const r = await runtime;
      const dialog = (r as any).dialog;
      const invoke = (r as any).invoke;
      if (!dialog?.save || !invoke) {
        throw new Error($t('capsules.pack_tauri_only'));
      }

      const suggested = row.path
        ? row.path.replace(/manifest\.json$/i, 'capsule.ndc')
        : `capsule-${(row.run_id ?? row.id).slice(0, 8)}.ndc`;

      const outPath = await dialog.save({
        title: $t('capsules.save_title'),
        defaultPath: suggested,
        filters: [{ name: $t('capsules.file_type'), extensions: ['ndc'] }],
      });

      if (!outPath) return;

      await invoke('capsule_pack_from_receipt', {
        receiptId: row.id,
        outPath: outPath,
      });

      packedPaths = { ...packedPaths, [row.id]: outPath };
    } catch (e: any) {
      actionError = e?.message ?? String(e);
    } finally {
      busy = { ...busy, [row.id]: false };
    }
  }

  function openDelete(row: Row) {
    deleteTarget = row;
    confirmDeleteOpen = true;
  }

  async function confirmDelete() {
    if (!deleteTarget) return;
    deleteBusy = true;
    actionError = null;
    try {
      await DB.query('DELETE FROM receipts WHERE id = ?', [deleteTarget.id]);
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
      await load();
    } catch (e: any) {
      actionError = e?.message ?? String(e);
    } finally {
      clearBusy = false;
      confirmClearOpen = false;
    }
  }

  onMount(load);
</script>

<section class="section">
  <div class="container">
    <div class="level">
      <div class="level-left">
        <h1 class="title is-4">{$t('capsules.title')}</h1>
      </div>
      <div class="level-right">
        <div class="buttons">
          <button class="button is-small" type="button" on:click={load}>
            <span class="icon"><Icon name="RefreshCcw" size={14} /></span>
            <span>{$t('actions.refresh')}</span>
          </button>
          <button class="button is-small is-danger is-light" type="button" on:click={() => (confirmClearOpen = true)} disabled={!rows.length}>
            <span class="icon"><Icon name="Trash2" size={14} /></span>
            <span>{$t('actions.delete_all')}</span>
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
    {:else if rows.length === 0}
      <div class="box has-text-centered">
        <p>{$t('capsules.empty_title')}</p>
        <p class="is-size-7 has-text-grey mt-2">{$t('capsules.empty_body')}</p>
      </div>
    {:else}
      <div class="box">
        <table class="table is-fullwidth is-striped is-hoverable">
          <thead>
            <tr>
              <th>{$t('capsules.headers.created')}</th>
              <th>{$t('capsules.headers.job')}</th>
              <th>{$t('capsules.headers.run')}</th>
              <th>{$t('capsules.headers.merkle')}</th>
              <th>{$t('capsules.headers.manifest')}</th>
              <th>{$t('capsules.headers.status')}</th>
              <th style="width:320px">{$t('capsules.headers.actions')}</th>
            </tr>
          </thead>
          <tbody>
            {#each rows as r (r.id)}
              <tr>
                <td>{fmt(r.created_at)}</td>
                <td>{r.job_name ?? $t('common.none')}</td>
                <td><span class="is-family-monospace">{r.run_id ?? $t('common.none')}</span></td>
                <td><span class="is-family-monospace">{(r.merkle_root ?? '').slice(0, 12)}...</span></td>
                <td><span class="is-family-monospace">{(r.manifest_hash ?? '').slice(0, 10)}...</span></td>
                <td>
                  {#if r.verified}
                    <span class="tag is-success is-light">{$t('capsules.verified')}</span>
                  {:else}
                    <span class="tag is-light">{$t('capsules.unverified')}</span>
                  {/if}
                </td>
                <td>
                  <div class="buttons are-small">
                    <button class="button" type="button" on:click={() => pack(r)} disabled={!!busy[r.id]}>
                      <span class="icon"><Icon name="Package" size={14} /></span>
                      <span>{busy[r.id] ? $t('capsules.packing') : $t('capsules.pack')}</span>
                    </button>
                    <Link class="button is-light" to={`/receipts/${encodeURIComponent(r.id)}`}>
                      <span class="icon"><Icon name="FileSignature" size={14} /></span>
                      <span>{$t('actions.receipt')}</span>
                    </Link>
                    <button class="button is-danger is-light" type="button" on:click={() => openDelete(r)}>
                      <span class="icon"><Icon name="Trash2" size={14} /></span>
                      <span>{$t('actions.delete')}</span>
                    </button>
                  </div>
                  {#if packedPaths[r.id]}
                    <div class="is-size-7 has-text-grey mt-1">{$t('actions.saved')}: <code>{packedPaths[r.id]}</code></div>
                  {/if}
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
  title={$t('capsules.clear_title')}
  message={$t('capsules.clear_message')}
  confirmText={$t('actions.delete_all')}
  cancelText={$t('actions.cancel')}
  kind="danger"
  busy={clearBusy}
  on:confirm={confirmClearAll}
/>

<ConfirmModal
  bind:open={confirmDeleteOpen}
  title={$t('capsules.delete_title')}
  message={deleteTarget ? $t('capsules.delete_message', { values: { id: deleteTarget.id } })   : $t('modal.confirm_message')}
  confirmText={$t('actions.delete')}
  cancelText={$t('actions.cancel')}
  kind="danger"
  busy={deleteBusy}
  on:confirm={confirmDelete}
  on:cancel={() => { deleteTarget = null; }}
/>
