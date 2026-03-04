<script lang="ts">
  import { onMount } from 'svelte';
  import { Link } from 'svelte-routing';
  import { _ as t } from 'svelte-i18n';
  import Icon from '@/lib/components/common/Icon.svelte';
  import ConfirmModal from '@/lib/components/common/ConfirmModal.svelte';
  import { DB } from '@/lib/api/tauri';

  type JobRow = {
    id: string;
    name: string;
    source_name?: string | null;
    dest_name?: string | null;
    policy_name?: string | null;
    enabled?: number | null;
    created_at?: string | null;
  };

  let jobs: JobRow[] = [];
  let loading = true;
  let error: string | null = null;
  let actionError: string | null = null;

  let confirmDeleteOpen = false;
  let deleteTarget: JobRow | null = null;
  let deleteBusy = false;

  async function load() {
    loading = true;
    error = null;
    actionError = null;
    try {
      const [rows] = await DB.query<any>(
        `SELECT j.id,
                j.name,
                j.enabled,
                j.created_at,
                s.name as source_name,
                d.name as dest_name,
                p.name as policy_name
         FROM jobs j
         LEFT JOIN endpoints s ON s.id = j.source
         LEFT JOIN endpoints d ON d.id = j.destination
         LEFT JOIN policies p ON p.id = j.policy_id
         ORDER BY j.created_at DESC`,
        []
      );

      jobs = (rows ?? []).map((r: any) => ({
        id: String(r.id ?? ''),
        name: String(r.name ?? ''),
        source_name: r.source_name ?? null,
        dest_name: r.dest_name ?? null,
        policy_name: r.policy_name ?? null,
        enabled: r.enabled ?? null,
        created_at: r.created_at ?? null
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

  function openDelete(job: JobRow) {
    deleteTarget = job;
    confirmDeleteOpen = true;
  }

  async function confirmDelete() {
    if (!deleteTarget) return;
    deleteBusy = true;
    actionError = null;
    try {
      await DB.query('DELETE FROM jobs WHERE id = ?', [deleteTarget.id]);
      await load();
    } catch (e: any) {
      actionError = e?.message ?? String(e);
    } finally {
      deleteBusy = false;
      confirmDeleteOpen = false;
      deleteTarget = null;
    }
  }

  onMount(load);
</script>

<section class="section">
  <div class="container">
    <div class="level">
      <div class="level-left">
        <h1 class="title is-4">{$t('jobs.title')}</h1>
      </div>
      <div class="level-right">
        <div class="buttons">
          <button class="button is-small" type="button" on:click={load}>
            <span class="icon"><Icon name="RefreshCcw" size={14} /></span>
            <span>{$t('actions.refresh')}</span>
          </button>

          <Link class="button is-primary is-small" to="/jobs/new">
            <span class="icon"><Icon name="Plus" size={14} /></span>
            <span>{$t('jobs.create_job')}</span>
          </Link>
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
    {:else if jobs.length === 0}
      <div class="box has-text-centered">
        <p>{$t('jobs.empty_title')}</p>
        <p class="is-size-7 has-text-grey mt-2">{$t('jobs.empty_body')}</p>
        <Link class="button is-primary mt-3" to="/jobs/new">
          {$t('jobs.create_job')}
        </Link>
      </div>
    {:else}
      <div class="box">
        <table class="table is-fullwidth is-striped is-hoverable">
          <thead>
            <tr>
              <th>{$t('jobs.headers.name')}</th>
              <th>{$t('jobs.headers.endpoints')}</th>
              <th>{$t('jobs.headers.policy')}</th>
              <th>{$t('jobs.headers.enabled')}</th>
              <th>{$t('jobs.headers.created')}</th>
              <th style="width: 220px">{$t('jobs.headers.actions')}</th>
            </tr>
          </thead>
          <tbody>
            {#each jobs as j (j.id)}
              <tr>
                <td>
                  <strong>{j.name}</strong>
                  <div class="is-size-7 has-text-grey">
                    <span class="is-family-monospace">{j.id}</span>
                  </div>
                </td>
                <td>
                  <span class="tag is-light">{j.source_name ?? $t('common.none')}</span>
                  <span class="mx-1">-></span>
                  <span class="tag is-light">{j.dest_name ?? $t('common.none')}</span>
                </td>
                <td><span class="tag is-light">{j.policy_name ?? $t('common.none')}</span></td>
                <td>
                  {#if j.enabled}
                    <span class="tag is-success is-light">{$t('common.enabled')}</span>
                  {:else}
                    <span class="tag is-light">{$t('common.disabled')}</span>
                  {/if}
                </td>
                <td>{fmt(j.created_at)}</td>
                <td>
                  <div class="buttons are-small">
                    <Link class="button is-light" to={`/jobs/${encodeURIComponent(j.id)}`}>
                      <span class="icon"><Icon name="Pencil" size={14} /></span>
                      <span>{$t('actions.edit')}</span>
                    </Link>
                    <Link class="button is-light" to={`/runs?job_id=${encodeURIComponent(j.id)}`}>
                      <span class="icon"><Icon name="History" size={14} /></span>
                      <span>{$t('jobs.view_runs')}</span>
                    </Link>
                    <button class="button is-danger is-light" type="button" on:click={() => openDelete(j)}>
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
  bind:open={confirmDeleteOpen}
  title={$t('jobs.delete_title')}
  message={$t('jobs.delete_message', { values: { name: deleteTarget?.name ?? '' } })}
  confirmText={$t('actions.delete')}
  cancelText={$t('actions.cancel')}
  kind="danger"
  busy={deleteBusy}
  on:confirm={confirmDelete}
  on:cancel={() => (deleteTarget = null)}
/>
