<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import Icon from '@/lib/components/common/Icon.svelte';
  import { Engine } from '@/lib/api/tauri';
  import { t } from 'svelte-i18n';

  export let jobId: string;

  const dispatch = createEventDispatcher<{
    started: { jobId: string };
    done: { jobId: string; plan: any; summary: string };
    error: { jobId: string; message: string };
  }>();

  let busy = false;
  let error: string | null = null;
  let summary = '';

  function humanBytes(n?: number) {
    if (!n || n <= 0) return $t('common.bytes_zero');
    const k = 1024, u = ['B','KB','MB','GB','TB'];
    const i = Math.floor(Math.log(n)/Math.log(k));
    return `${(n/Math.pow(k, i)).toFixed(1)} ${u[i]}`;
  }

  function makeSummary(p: any) {
    const files = p?.files_total ?? p?.files ?? p?.length ?? 0;
    const bytes = p?.bytes_total ?? p?.bytes ?? 0;
    if (files || bytes) return $t('jobs.plan.summary', { values: { files, bytes: humanBytes(bytes) } });
    return $t('jobs.plan.ready');
  }

  async function plan() {
    if (!jobId || busy) return;
    busy = true; error = null; summary = '';
    dispatch('started', { jobId });
    try {
      const p = await Engine.plan({ job_id: jobId });
      summary = makeSummary(p);
      dispatch('done', { jobId, plan: p, summary });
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
        aria-label={$t('actions.plan')}
        on:click|preventDefault={plan}
        disabled={busy}>
  <Icon name="ListChecks" size={14} className="mr-1" />
  {busy ? $t('actions.planning') : $t('actions.plan')}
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
