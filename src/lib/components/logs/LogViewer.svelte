<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import Icon from '@/lib/components/common/Icon.svelte';
  import ConfirmModal from '@/lib/components/common/ConfirmModal.svelte';
  import { Logging, Events } from '@/lib/api/tauri';
  import { t } from 'svelte-i18n';

  type Level = 'info' | 'warn' | 'error' | 'debug' | 'trace';
  type Row = { id: number; ts: string; level: Level; message: string; fields?: any };

  const levelKey: Record<Level, string> = {
    info: 'logs.level.info',
    warn: 'logs.level.warn',
    error: 'logs.level.error',
    debug: 'logs.level.debug',
    trace: 'logs.level.trace'
  };

  let rows: Row[] = [];
  let loading = false;
  let err: string | null = null;
  let confirmClearOpen = false;
  let clearBusy = false;

  let q = '';
  let limit = 500;

  
  let show: Record<Level, boolean> = {
    info: true, warn: true, error: true, debug: false, trace: false
  };

  function toggle(l: Level) { show[l] = !show[l]; }

  async function load() {
    loading = true; err = null;
    try {
      const data = await Logging.list({ limit, q: q || undefined });
      rows = (data as any[]).map((r, i) => ({
        id: Number(r.id ?? i),
        ts: r.ts ?? r.time ?? new Date().toISOString(),
        level: String(r.level ?? 'info').toLowerCase() as Level,
        message: r.message ?? '',
        fields: r.fields ?? r.ctx ?? {}
      }));
    } catch (e: any) {
      err = e?.message ?? String(e);
    } finally {
      loading = false;
    }
  }

  async function clearAll() {
    clearBusy = true;
    err = null;
    try {
      await Logging.clear();
      rows = [];
    } catch (e: any) {
      err = e?.message ?? String(e);
    } finally {
      clearBusy = false;
      confirmClearOpen = false;
    }
  }

  
  let unlisten: (() => void) | null = null;
  onMount(async () => {
    await load();
    try {
      unlisten = await Events.onJobLog((e: any) => {
        const r: Row = {
          id: Date.now(),
          ts: e?.ts ?? new Date().toISOString(),
          level: String(e?.level ?? 'info').toLowerCase() as Level,
          message: e?.message ?? '',
          fields: e
        };
        rows = [r, ...rows].slice(0, limit);
      });
    } catch {}
  });
  onDestroy(() => { try { unlisten?.(); } catch {} });

  $: filtered = rows.filter(r =>
    show[r.level] &&
    (q ? (r.message + JSON.stringify(r.fields || {})).toLowerCase().includes(q.toLowerCase()) : true)
  );

  const fmt = (ts: string) => {
    try { return new Date(ts).toLocaleString(); } catch { return ts; }
  };
</script>

<div class="toolbar">
  <div class="left">
    <h2 class="title is-5">{$t('logs.title')}</h2>
    <div class="buttons has-addons">
      <button type="button" class="button is-small" class:is-dark={show.info} aria-pressed={show.info} on:click={() => toggle('info')}>{$t(levelKey.info)}</button>
      <button type="button" class="button is-small" class:is-warning={show.warn} aria-pressed={show.warn} on:click={() => toggle('warn')}>{$t(levelKey.warn)}</button>
      <button type="button" class="button is-small" class:is-danger={show.error} aria-pressed={show.error} on:click={() => toggle('error')}>{$t(levelKey.error)}</button>
      <button type="button" class="button is-small" class:is-light={!show.debug} aria-pressed={show.debug} on:click={() => toggle('debug')}>{$t(levelKey.debug)}</button>
      <button type="button" class="button is-small" class:is-light={!show.trace} aria-pressed={show.trace} on:click={() => toggle('trace')}>{$t(levelKey.trace)}</button>
      <button type="button" class="button is-small" on:click={() => { show = { info:true, warn:true, error:true, debug:false, trace:false }; }}>{$t('actions.reset')}</button>
    </div>
  </div>

  <div class="right">
    <div class="field has-addons">
      <div class="control">
        <input
          class="input is-small"
          type="search"
          placeholder={$t('logs.filter_placeholder')}
          bind:value={q}
          on:keydown={(e) => e.key === 'Enter' && load()}
          aria-label={$t('logs.filter_aria')}
        />
      </div>
      <div class="control">
        <button type="button" class="button is-small" on:click={load} aria-label={$t('actions.refresh')}>
          <Icon name="RefreshCcw" size={16} />
        </button>
      </div>
      <div class="control">
        <button type="button" class="button is-small is-danger is-light" on:click={() => (confirmClearOpen = true)} disabled={!rows.length} aria-label={$t('logs.clear_all')}>
          <Icon name="Trash2" size={16} />
        </button>
      </div>
    </div>
  </div>
</div>

{#if loading}
  <progress class="progress is-small is-info" max="100">{$t('common.loading')}</progress>
{:else if err}
  <div class="notification is-danger is-light">{err}</div>
{:else if filtered.length === 0}
  <div class="box">{$t('logs.empty')}</div>
{:else}
  <div class="loglist" role="table" aria-label={$t('logs.table_aria')}>
    {#each filtered as r (r.id + r.ts)}
      <div class="row" role="row">
        <div class="cell ts" role="cell">{fmt(r.ts)}</div>
        <div class="cell" role="cell">
          <span class="tag"
            class:lv-info={r.level === 'info'}
            class:lv-warn={r.level === 'warn'}
            class:lv-error={r.level === 'error'}
            class:lv-debug={r.level === 'debug'}
            class:lv-trace={r.level === 'trace'}
          >
            {$t(levelKey[r.level])}
          </span>
        </div>
        <div class="cell msg" role="cell">{r.message}</div>
        <div class="cell ctx" role="cell">
          {#if r.fields && Object.keys(r.fields).length}
            <pre>{JSON.stringify(r.fields, null, 2)}</pre>
          {/if}
        </div>
      </div>
    {/each}
  </div>
{/if}

<ConfirmModal
  bind:open={confirmClearOpen}
  title={$t('logs.clear_title')}
  message={$t('logs.clear_message')}
  confirmText={$t('actions.clear_all')}
  cancelText={$t('actions.cancel')}
  kind="danger"
  busy={clearBusy}
  on:confirm={clearAll}
/>

<style>
  .toolbar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: .75rem;
    gap: .75rem;
    flex-wrap: wrap;
  }
  .loglist {
    max-height: 62vh;
    overflow: auto;
    border: 1px solid rgba(255,255,255,.06);
    border-radius: 10px;
  }
  .row {
    display: grid;
    grid-template-columns: 190px 84px 1fr auto;
    gap: 10px;
    padding: 8px 12px;
    border-bottom: 1px dotted rgba(255,255,255,.06);
  }
  .row:hover { background: rgba(255,255,255,.03); }
  .ts { opacity: .85; font-variant-numeric: tabular-nums; }
  .ctx pre {
    margin: 0;
    font-size: .76rem;
    background: rgba(255,255,255,.03);
    border-radius: 6px;
    padding: .4rem .5rem;
    max-width: 520px;
    overflow: auto;
  }

  
  .tag.lv-info  { background: #209cee22; color: #cfe9ff; }
  .tag.lv-warn  { background: #ffdd5722; color: #ffe8b3; }
  .tag.lv-error { background: #ff386022; color: #ffc0cb; }
  .tag.lv-debug { background: #8899aa22; color: #d6dde3; }
  .tag.lv-trace { background: #8a4d7622; color: #e1c6dc; }
</style>
