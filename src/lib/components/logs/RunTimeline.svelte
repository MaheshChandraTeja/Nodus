<script lang="ts">
  import Icon from '@/lib/components/common/Icon.svelte';
  import { Events } from '@/lib/api/tauri';

  export let runId: string | null = null;

  type Item = {
    stage: 'scan'|'diff'|'plan'|'transfer'|'verify'|'commit'|'finish'|'error';
    ts: string;
    detail?: string;
    filesDone?: number;
    filesTotal?: number;
    completedBytes?: number;
    totalBytes?: number;
    throughputBps?: number;
  };

  const order = ['scan','diff','plan','transfer','verify','commit','finish','error'] as const;
  let items: Item[] = [];
  let unlisten: (() => void) | null = null;

  const formatMb = (bytes: number) => (bytes / 1_048_576).toFixed(2);
  const formatMbps = (bytesPerSecond: number) => (bytesPerSecond / 1_000_000).toFixed(2);

  (async () => {
    unlisten = await Events.onJobProgress((e) => {
      if (runId && e.runId !== runId) return;
      items = [...items, {
        stage: e.stage, ts: e.ts ?? new Date().toISOString(), detail: e.detail,
        filesDone: e.filesDone, filesTotal: e.filesTotal, completedBytes: e.completedBytes,
        totalBytes: e.totalBytes, throughputBps: e.throughputBps
      }];
    });
  })();
</script>

<div class="timeline">
  {#each items.sort((a,b) => order.indexOf(a.stage) - order.indexOf(b.stage)) as it (it.ts + it.stage)}
    <div class="node">
      <div class="dot" class:done={it.stage!=='error'} class:error={it.stage==='error'}></div>
      <div class="card">
        <div class="head">
          <strong class="stage">{it.stage.toUpperCase()}</strong>
          <span class="ts">{new Date(it.ts).toLocaleTimeString()}</span>
        </div>
        {#if it.detail}<div class="detail">{it.detail}</div>{/if}
        <div class="nums">
          {#if it.filesTotal !== undefined}
            <span><Icon name="File" size={14} /> {it.filesDone ?? 0}/{it.filesTotal}</span>
          {/if}
          {#if it.totalBytes !== undefined}
            <span><Icon name="HardDrive" size={14} /> {formatMb(it.completedBytes ?? 0)} / {formatMb(it.totalBytes)} MB</span>
          {/if}
          {#if it.throughputBps !== undefined}
            <span><Icon name="Activity" size={14} /> {formatMbps(it.throughputBps ?? 0)} Mbps</span>
          {/if}
        </div>
      </div>
    </div>
  {/each}
</div>

<style>
  .timeline { position: relative; margin-left: 12px; padding-left: 16px; }
  .timeline::before { content: ""; position: absolute; left: 8px; top: 0; bottom: 0; width: 2px; background: rgba(255,255,255,.12); }
  .node { position: relative; margin: 8px 0 16px 0; }
  .dot { position: absolute; left: -2px; top: 8px; width: 12px; height: 12px; border-radius: 50%; background: #888; }
  .dot.done { background: #21c997; }
  .dot.error { background: #ff5252; }
  .card { margin-left: 16px; border: 1px solid rgba(255,255,255,.08); border-radius: 10px; padding: 8px 12px; background: rgba(255,255,255,.03); }
  .head { display: flex; gap: 10px; align-items: baseline; }
  .stage { letter-spacing: .5px; }
  .ts { opacity: .8; font-variant-numeric: tabular-nums; }
  .nums { display: flex; gap: 16px; margin-top: 6px; opacity: .95; }
  .nums span { display: inline-flex; gap: 6px; align-items: center; }
</style>
