<script lang="ts">
  import { onMount } from 'svelte';
  import {
    sqlRows, DB, pickFolder,
    parseConfig, prettyPath,
    updateEndpoint, deleteEndpoint
  } from '@/lib/api/tauri';

  import { Folder, Trash2 as Trash, Edit3 as Edit, Save, X, Clipboard } from 'lucide-svelte';
  import { t } from 'svelte-i18n';

  type Endpoint = { id: string; name: string; kind: string; config: any; updated_at?: string };

  let endpoints: Endpoint[] = [];
  let loading = true;
  let error: string | null = null;

  
  let editId: string | null = null;
  let draft: Endpoint | null = null;

  
  let toDelete: Endpoint | null = null;

  const kinds = ['local', 'remote', 'cloud'];

  function kindLabel(k: string) {
    const key = `endpoints.kind.${k}`;
    const translated = $t(key);
    return translated === key ? k : translated;
  }

  async function load() {
    loading = true; error = null;
    try {
      const rows = await sqlRows<any>(
        'SELECT id, name, kind, config, updated_at FROM endpoints ORDER BY updated_at DESC'
      );
      endpoints = rows.map(r => ({ ...r, config: parseConfig(r.config) }));
    } catch (e: any) {
      error = e?.message ?? String(e);
    } finally {
      loading = false;
    }
  }
  onMount(load);

  
  function startEdit(e: Endpoint, ev?: Event) {
    ev?.preventDefault();
    editId = e.id;
    draft = JSON.parse(JSON.stringify(e)); 
  }
  function cancelEdit(ev?: Event) {
    ev?.preventDefault();
    editId = null; draft = null;
  }
  async function saveEdit(ev?: Event) {
    ev?.preventDefault();
    if (!draft) return;
    await updateEndpoint(draft.id, { name: draft.name, kind: draft.kind, config: draft.config });
    editId = null; draft = null;
    await load();
  }

  async function chooseLocalPath() {
    if (!draft) return;
    const p = await pickFolder();
    if (p) draft.config = { ...(draft.config ?? {}), path: p };
  }

  
  async function addLocal() {
    const p = await pickFolder(); if (!p) return;
    const id = crypto.randomUUID();
    await DB.query('CREATE endpoints CONTENT $data RETURN *', {
      data: {
        id,
        name: `${$t('endpoints.local_prefix')} (${p.split(/[\\/]/).pop() ?? p})`,
        kind: 'local',
        config: { path: p },
        created_at: new Date().toISOString(),
        updated_at: new Date().toISOString()
      }
    });
    await load();
  }

  
  function askDelete(e: Endpoint, ev: Event) {
    ev.preventDefault();
    ev.stopPropagation();
    toDelete = e;
  }
  async function confirmDelete() {
    if (!toDelete) return;
    await deleteEndpoint(toDelete.id);
    toDelete = null;
    await load();
  }
  function closeDelete() { toDelete = null; }

  async function copy(text: string) {
    try { await navigator.clipboard.writeText(text); } catch {  }
  }
</script>

{#if loading}
  <div class="box"><p class="has-text-grey">{$t('endpoints.loading')}</p></div>
{:else if error}
  <div class="notification is-danger is-light">{error}</div>
{:else}
  <div class="box endpoints">
    {#if endpoints.length === 0}
      <div class="empty">
        <p class="mb-3">{$t('endpoints.empty_title')}</p>
        <button class="button is-primary" type="button" on:click={addLocal}>{$t('endpoints.add_local')}</button>
      </div>
    {:else}
      {#each endpoints as e (e.id)}
        <div class="row">
          <div class="info">
            {#if editId === e.id && draft}
              <div class="title-line">
                <input class="input name" bind:value={draft.name} placeholder={$t('endpoints.name_placeholder')} />
                <span class="tag kind">{kindLabel(draft.kind)}</span>
              </div>

              {#if draft.kind === 'local'}
                <div class="path-line">
                  <Folder size={16} />
                  <span class="mono">{prettyPath(draft.config?.path ?? '')}</span>
                  <button class="button is-small is-light ml-2" type="button" on:click={chooseLocalPath}>{$t('endpoints.browse')}</button>
                  <button class="button is-small is-light" type="button" on:click={() => copy(draft?.config?.path ?? '')}>
                    <Clipboard size={14} class="mr-1" /> {$t('actions.copy')}
                  </button>
                </div>
              {/if}
            {:else}
              <div class="title-line">
                <strong class="name">{e.name}</strong>
                <span class="tag kind">{kindLabel(e.kind)}</span>
              </div>
              {#if e.kind === 'local'}
                <div class="path-line">
                  <Folder size={16} />
                  <span class="mono">{prettyPath(e.config?.path ?? '')}</span>
                  <button class="button is-small is-light" type="button" on:click={(ev)=>startEdit(e, ev)}>
                    <Edit size={14} class="mr-1" /> {$t('actions.edit')}
                  </button>
                  <button class="button is-small is-light" type="button" on:click={() => copy(e.config?.path ?? '')}>
                    <Clipboard size={14} class="mr-1" /> {$t('actions.copy')}
                  </button>
                </div>
              {/if}
            {/if}
          </div>

          <div class="actions">
            {#if editId === e.id && draft}
              <div class="select is-small">
                <select bind:value={draft.kind}>
                  {#each kinds as k}<option value={k}>{kindLabel(k)}</option>{/each}
                </select>
              </div>
              <button class="button is-small is-primary ml-2" type="button" on:click={saveEdit}>
                <Save size={14} class="mr-1" /> {$t('actions.save')}
              </button>
              <button class="button is-small ml-1" type="button" on:click={cancelEdit}>
                <X size={14} class="mr-1" /> {$t('actions.cancel')}
              </button>
            {:else}
              <div class="select is-small">
                <select disabled>
                  <option>{kindLabel(e.kind)}</option>
                </select>
              </div>
              <button class="button is-small is-light ml-2" type="button" on:click={(ev)=>startEdit(e, ev)}>
                <Edit size={14} class="mr-1" /> {$t('endpoints.rename_edit')}
              </button>
              <button class="button is-small is-danger is-light ml-2" type="button" on:click={(ev)=>askDelete(e, ev)}>
                <Trash size={14} class="mr-1" /> {$t('actions.delete')}
              </button>
            {/if}
          </div>
        </div>
        <hr>
      {/each}

      <div class="actions-footer">
        <button class="button is-light" type="button" on:click={addLocal}>{$t('endpoints.add_local')}</button>
      </div>
    {/if}
  </div>
{/if}


{#if toDelete}
  <div class="modal is-active">
    <button class="modal-background" type="button" aria-label={$t('actions.close')} on:click={closeDelete}></button>
    <div class="modal-card">
      <header class="modal-card-head">
        <p class="modal-card-title">{$t('endpoints.delete_title')}</p>
        <button class="delete" aria-label={$t('actions.close')} on:click={closeDelete}></button>
      </header>
      <section class="modal-card-body">
        <p>{$t('endpoints.delete_message', { values: { name: toDelete.name } })}</p>
        <p class="is-size-7 has-text-grey mt-2">
          {$t('endpoints.delete_hint')}
        </p>
      </section>
      <footer class="modal-card-foot">
        <button class="button" type="button" on:click={closeDelete}>{$t('actions.cancel')}</button>
        <button class="button is-danger" type="button" on:click={confirmDelete}>{$t('actions.delete')}</button>
      </footer>
    </div>
  </div>
{/if}

<style>
  .endpoints .row {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: center;
    gap: 12px;
    padding: 6px 0;
  }
  .title-line { display:flex; align-items:center; gap:10px; flex-wrap:wrap; }
  .name { font-size: 1.05rem; }
  .kind { text-transform: capitalize; opacity: .9; }
  .path-line {
    display:flex; align-items:center; gap:8px; margin-top: 4px; flex-wrap: wrap;
  }
  .mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, "Liberation Mono", monospace; }
  .actions { display:flex; align-items:center; justify-content:flex-end; }
  .actions-footer { display:flex; justify-content:flex-end; }
  .empty { text-align:center; padding:24px 0; }
  .input.name { max-width: 420px; }
  hr { border-color: rgba(255,255,255,.06); }
</style>
