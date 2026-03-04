<script lang="ts">
  import { Events } from '@/lib/api/tauri';
  import { t } from 'svelte-i18n';

  type Item = { ts: string; kind: 'log' | 'state' | 'progress'; text: string };

  let items: Item[] = [];

  (async () => {
    await Events.onJobLog((e) => {
      const level = String(e.level ?? '').toUpperCase();
      const prefix = level ? `${level}: ` : '';
      items = [{ ts: e.ts, kind: 'log', text: `${prefix}${e.message ?? ''}` }, ...items].slice(0, 200);
    });
    await Events.onJobState((e) => {
      const runId = e.runId ?? '';
      const state = e.state ?? '';
      items = [{
        ts: e.ts ?? new Date().toISOString(),
        kind: 'state',
        text: $t('dashboard.activity.run_state', { values: { run_id: runId, state } })
      }, ...items].slice(0, 200);
    });
    await Events.onJobProgress((e) => {
      if (!e.stage) return;
      const done = e.filesDone ?? 0;
      const total = e.filesTotal ?? 0;
      items = [{
        ts: e.ts ?? new Date().toISOString(),
        kind: 'progress',
        text: $t('dashboard.activity.progress', { values: { stage: e.stage, done, total } })
      }, ...items].slice(0, 200);
    });
  })();
</script>

<div class="box">
  <h3 class="title is-6">{$t('dashboard.activity_title')}</h3>
  <div class="feed">
    {#each items as it (it.ts + it.text)}
      <div class="row">
        <span class="ts">{new Date(it.ts).toLocaleTimeString()}</span>
        <span class="kind">{$t(`dashboard.activity_kind.${it.kind}`)}</span>
        <span class="text">{it.text}</span>
      </div>
    {/each}
  </div>
</div>

<style>
  .feed { max-height: 50vh; overflow:auto; }
  .row { display:grid; grid-template-columns: 110px 80px 1fr; gap: 10px; padding: 6px 0; border-bottom: 1px dotted rgba(255,255,255,.06); }
  .ts { font-variant-numeric: tabular-nums; opacity:.8; }
  .kind { text-transform: uppercase; letter-spacing: .5px; opacity:.8; }
  .text { }
</style>
