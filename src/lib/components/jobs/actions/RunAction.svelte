<script lang="ts">
  import { onDestroy } from 'svelte';
  import { createEventDispatcher } from 'svelte';
  import Icon from '@/lib/components/common/Icon.svelte';
  import { Engine, Events } from '@/lib/api/tauri';
  import { t } from 'svelte-i18n';

  export let jobId: string;
  export let dryRun: boolean = false;

  const dispatch = createEventDispatcher<{
    started: { jobId: string; runId: string };
    progress: { runId: string; stage: string; completedBytes?: number; totalBytes?: number };
    state: { runId: string; state: string; rc?: number };
    finished: { runId: string; state: string };
    error: { jobId: string; message: string };
  }>();

  let running = false;
  let lastMsg = '';
  let bytes = 0;
  let total = 0;
  let error: string | null = null;

  const unsubs: Array<() => void> = [];
  onDestroy(() => unsubs.forEach(u => u && u()));

  const toMB = (b: number) => b / 1_048_576;
  const pct  = (done: number, all: number) => (all > 0 ? Math.floor((100 * done) / all) : 0);
  const safeNumber = (n: number) => Number.isFinite(n) ? n : 0;
  const fmtMB = (n: number) => safeNumber(toMB(n)).toFixed(2);

  $: progressValue = (Number.isFinite(total) && total > 0 && Number.isFinite(bytes))
    ? pct(bytes, total)
    : null;

  async function run() {
    if (!jobId || running) return;
    error = null; lastMsg = $t('jobs.run.queued').toLowerCase(); bytes = 0; total = 0; running = true;

    try {
      const runId = await Engine.run({ job_id: jobId, dry_run: dryRun });
      dispatch('started', { jobId, runId });

      const u1 = await Events.onJobProgress((e) => {
        if (e.runId !== runId) return;
        lastMsg = e.stage;
        if (typeof e.completedBytes === 'number') bytes = e.completedBytes;
        if (typeof e.totalBytes === 'number')     total = e.totalBytes;
        dispatch('progress', { runId, stage: e.stage, completedBytes: e.completedBytes, totalBytes: e.totalBytes });
      });

      const u2 = await Events.onJobState((e) => {
        if (e.runId !== runId) return;
        lastMsg = e.state;
        dispatch('state', { runId, state: e.state, rc: e.rc });
        if (['completed', 'failed', 'cancelled', 'completed_dry_run'].includes(e.state)) {
          running = false;
          dispatch('finished', { runId, state: e.state });
        }
      });

      unsubs.push(u1, u2);
    } catch (e: any) {
      error = e?.message ?? String(e);
      running = false;
      dispatch('error', { jobId, message: error ?? '' });
    }
  }
</script>

<button class="card-footer-item button is-text is-success"
        type="button"
        aria-label={$t('actions.run')}
        on:click|preventDefault={run}
        disabled={running}>
  <Icon name="Play" size={14} className="mr-1" />
  {#if running}
    {dryRun ? $t('actions.dry_running') : $t('actions.running')}
  {:else}
    {dryRun ? $t('actions.dry_run') : $t('actions.run')}
  {/if}
</button>

{#if running}
  <div class="note">
    {#if progressValue !== null}
      <progress class="progress is-small is-primary" max="100" value={progressValue}>
        {progressValue}%
      </progress>
      <div class="is-size-7">{lastMsg} - {fmtMB(bytes)} / {fmtMB(total)} {$t('common.units.mb')}</div>
    {:else}
      <progress class="progress is-small is-primary" max="100">{$t('common.loading')}</progress>
      <div class="is-size-7">{lastMsg} - {fmtMB(bytes)} {$t('common.units.mb')}</div>
    {/if}
  </div>
{:else if error}
  <div class="note error">{error}</div>
{/if}

<style>
  .note { padding: 8px 12px; border-top: 1px solid rgba(255,255,255,.06); font-size: .85rem; }
  .note.error { color: #ffb4b4; border-top-color: rgba(255,100,100,.25); }
</style>
