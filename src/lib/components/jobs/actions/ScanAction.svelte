<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import Icon from '@/lib/components/common/Icon.svelte';
  import { Engine } from '@/lib/api/tauri';
  import { t } from 'svelte-i18n';

  export let jobId: string;

  const dispatch = createEventDispatcher<{
    started: { jobId: string };
    done: { jobId: string; result: any };
    error: { jobId: string; message: string };
  }>();

  let busy = false;
  let error: string | null = null;
  let summary = '';

  async function scan() {
    if (!jobId || busy) return;
    busy = true; error = null; summary = '';
    dispatch('started', { jobId });

    try {
      const res = await Engine.scan({ job_id: jobId });
      const files = (res as any)?.objectsDiscovered ?? (res as any)?.files ?? undefined;
      summary = typeof files === 'number'
        ? $t('jobs.scan.inventoried_short', { values: { count: files } })
        : $t('jobs.scan.complete_short');
      dispatch('done', { jobId, result: res });
    } catch (e: any) {
      error = e?.message ?? String(e);
      dispatch('error', { jobId, message: error ?? '' });
    } finally {
      busy = false;
    }
  }
</script>

<button class="card-footer-item button is-text"
        type="button"
        aria-label={$t('actions.scan')}
        on:click|preventDefault={scan}
        disabled={busy}>
  <Icon name="Search" size={14} className="mr-1" />
  {busy ? $t('actions.scanning') : $t('actions.scan')}
</button>

{#if error}
  <div class="note error">{error}</div>
{:else if summary}
  <div class="note">{summary}</div>
{/if}

<style>
  .note { padding: 8px 12px; border-top: 1px solid rgba(255,255,255,.06); font-size: .85rem; }
  .note.error { color: #ffb4b4; border-top-color: rgba(255,100,100,.25); }
</style>
