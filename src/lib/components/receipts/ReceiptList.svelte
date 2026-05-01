<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from '@/lib/components/common/Icon.svelte';
  import { Commands } from '@/lib/api/tauri';
  import { Link, useLocation } from 'svelte-routing';
  import { t } from 'svelte-i18n';

  type Row = {
    id: string;
    run_id?: string;
    merkle_root: string;
    manifest_hash: string;
    path?: string;
    verified?: boolean;
    created_at?: string;
  };

  let rows: Row[] = [];
  let loading = true;
  let err: string | null = null;
  let q = '';
  let runFilter = '';
  let lastFilter = '';

  const location = useLocation();
  $: runFilter = (() => {
    const search = $location?.search ?? '';
    const params = new URLSearchParams(search);
    return params.get('run_id') ?? '';
  })();

  async function load() {
    loading = true;
    err = null;
    try {
      if (runFilter) {
        const [res] = await Commands.dbQuery<any>(
          'SELECT * FROM receipts WHERE run_id = ? ORDER BY created_at DESC',
          [runFilter]
        );
        rows = res ?? [];
      } else {
        const [res] = await Commands.dbQuery<any>(
          'SELECT * FROM receipts ORDER BY created_at DESC LIMIT 250',
          []
        );
        rows = res ?? [];
      }
    } catch (e: any) {
      err = e?.message ?? String(e);
    } finally {
      loading = false;
    }
  }

  onMount(load);
  $: if (runFilter !== lastFilter) {
    lastFilter = runFilter;
    load();
  }

  function matches(r: Row) {
    const s = ((r.id ?? '') + (r.merkle_root ?? '') + (r.path ?? '')).toLowerCase();
    return s.includes(q.toLowerCase());
  }
</script>

<div class="mb-3 is-flex is-justify-content-space-between is-align-items-center">
  <div class="is-flex is-align-items-center" style="gap: .5rem;">
    <h2 class="title is-5">{$t('receipts.title')}</h2>
    {#if runFilter}
      <span class="tag is-light">{$t('receipts.run_filter')} <span class="is-family-monospace">{runFilter}</span></span>
      <Link to="/receipts" class="button is-small is-light">{$t('actions.clear_filter')}</Link>
    {/if}
  </div>
  <input class="input is-small" placeholder={$t('receipts.search_placeholder')} bind:value={q} style="max-width:280px" />
</div>

{#if loading}
  <progress class="progress is-small is-info" max="100">{$t('common.loading')}</progress>
{:else if err}
  <div class="notification is-danger is-light">{err}</div>
{:else}
  <div class="table-container">
    <table class="table is-fullwidth is-hoverable is-striped is-size-7">
      <thead>
        <tr>
          <th>{$t('receipts.created')}</th>
          <th>{$t('receipts.merkle_root')}</th>
          <th>{$t('receipts.manifest')}</th>
          <th>{$t('receipts.status')}</th>
          <th class="has-text-right">{$t('receipts.actions')}</th>
        </tr>
      </thead>
      <tbody>
        {#each rows.filter(matches) as r}
          <tr>
            <td>{r.created_at ? new Date(r.created_at).toLocaleString() : $t('common.none')}</td>
            <td><code class="is-family-monospace">{r.merkle_root ? r.merkle_root.slice(0, 16) + '...' : $t('common.none')}</code></td>
            <td><code class="is-family-monospace">{r.manifest_hash ? r.manifest_hash.slice(0, 12) + '...' : $t('common.none')}</code></td>
            <td>
              {#if r.verified}
                <span class="tag is-success is-light">{$t('receipts.verified')}</span>
              {:else}
                <span class="tag is-light">{$t('receipts.unverified')}</span>
              {/if}
            </td>
            <td class="has-text-right">
              <Link to={`/receipts/${encodeURIComponent(r.id)}`} class="button is-small">
                <span class="icon"><Icon name="FileSignature" size={14} /></span><span>{$t('actions.open')}</span>
              </Link>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{/if}
