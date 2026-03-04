<script lang="ts">
  import { onMount } from 'svelte';
  import { DB, normalizePolicy } from '@/lib/api/tauri';
  import PolicyEditor from '@/lib/components/jobs/PolicyEditor.svelte';
  import { Plus, Edit3 as Edit, Copy as Duplicate, Trash2 as Trash, Save } from 'lucide-svelte';
  import type { Policy } from '@/lib/types/policy';
  import { t } from 'svelte-i18n';

  
  type PolicyRow = Policy & { id?: string; name?: string | null; created_at?: string; updated_at?: string; _key?: string | number };

  let policies: PolicyRow[] = [];
  let loading = true;
  let error: string | null = null;

  
  let showEditor = false;
  let editingId: string | null = null;
  let editingPolicy: Policy | null = null;
  let editingName = '';

  let showConfirmDelete = false;
  let toDelete: PolicyRow | null = null;

  const newDefault: Policy = {
    mode: 'mirror',
    no_delete_on_source_delete: false,
    trash_on_delete: true,
    checksum: 'blake3',
    filters: { include: ['**/*'], exclude: ['.git/**', 'node_modules/**'] }
  };

  const defaultName = () => $t('policies.new_policy_name');

  async function load() {
    loading = true; error = null;
    try {
      
      const [rows] = await DB.query<any>(
        'SELECT COALESCE(id, rowid) AS _key, * FROM policies ORDER BY updated_at DESC',
        []
      );
      policies = (rows ?? []).map((r:any) => {
        const p = normalizePolicy(r);
        return {
          ...p,
          id: r.id,
          name: r.name ?? null,
          created_at: r.created_at,
          updated_at: r.updated_at,
          _key: r._key
        };
      });
    } catch (e:any) {
      error = e?.message ?? String(e);
    } finally {
      loading = false;
    }
  }
  onMount(load);

  function openCreate() {
    editingId = null;
    editingPolicy = structuredClone(newDefault);
    editingName = defaultName();
    showEditor = true;
  }
  function openEdit(row: PolicyRow) {
    editingId = row.id ?? null;
    editingPolicy = normalizePolicy(row);
    editingName = row.name ?? defaultName();
    showEditor = true;
  }
  function closeEditor() {
    showEditor = false;
    editingId = null;
    editingPolicy = null;
    editingName = '';
  }

  function modeLabel(mode?: string | null): string {
    if (!mode) return $t('common.unknown');
    const key = `policies.mode_tag.${mode}`;
    const translated = $t(key);
    return translated === key ? mode : translated;
  }

  async function savePolicy() {
    if (!editingPolicy) return;
    try {
      const safeName = (editingName || '').trim() || defaultName();
      if (editingId) {
        await DB.query(
          'UPDATE policies SET name=?, mode=?, no_delete_on_source_delete=?, trash_on_delete=?, checksum=?, filters=?, updated_at=datetime("now") WHERE id=?',
          [safeName, editingPolicy.mode, editingPolicy.no_delete_on_source_delete, editingPolicy.trash_on_delete, editingPolicy.checksum, editingPolicy.filters, editingId]
        );
      } else {
        await DB.query('CREATE policies CONTENT $data RETURN *', { data: { name: safeName, ...editingPolicy } });
      }
      closeEditor();
      await load();
    } catch (e:any) {
      alert($t('policies.save_failed', { values: { message: e?.message ?? String(e) } }));
    }
  }

  function askDelete(p: PolicyRow) { toDelete = p; showConfirmDelete = true; }
  function cancelDelete() { showConfirmDelete = false; toDelete = null; }
  async function confirmDelete() {
    if (!toDelete) return;
    try {
      await DB.query('DELETE FROM policies WHERE id = ?', [toDelete.id]);
      cancelDelete();
      await load();
    } catch (e:any) {
      alert($t('policies.delete_failed', { values: { message: e?.message ?? String(e) } }));
    }
  }

  async function duplicatePolicy(p: PolicyRow) {
    const copy: Policy = normalizePolicy(p);
    const name = $t('policies.copy_of', { values: { name: p.name ?? $t('policies.unnamed') } });
    await DB.query('CREATE policies CONTENT $data RETURN *', { data: { name, ...copy } });
    await load();
  }
</script>

<section class="section">
  <div class="container">
    <div class="level">
      <div class="level-left"><h1 class="title is-4">{$t('policies.title')}</h1></div>
      <div class="level-right">
        <button class="button is-primary" type="button" on:click={openCreate}>
          <Plus size={16} class="mr-1" /> {$t('actions.new_policy')}
        </button>
      </div>
    </div>

    {#if loading}
      <div class="box"><p class="has-text-grey">{$t('policies.loading')}</p></div>
    {:else if error}
      <div class="notification is-danger is-light">{error}</div>
    {:else if policies.length === 0}
      <div class="box has-text-centered">
        <p class="mb-3">{$t('policies.empty_title')}</p>
        <button class="button is-primary" type="button" on:click={openCreate}>{$t('policies.create_first')}</button>
      </div>
    {:else}
      <div class="box list">
        {#each policies as p (p.id ?? p._key)}
          <div class="row">
            <div class="left">
              <div class="name">{p.name ?? $t('policies.untitled')}</div>
              <div>
                <span class="tag is-light mr-2">{$t('policies.mode_label')}: {modeLabel(p.mode)}</span>
                <span class="tag is-light mr-2">{$t('policies.checksum_label')}: {p.checksum}</span>
                {#if p.no_delete_on_source_delete}
                  <span class="tag is-warning is-light mr-2">{$t('policies.keep_on_source_delete')}</span>
                {/if}
                {#if p.trash_on_delete}
                  <span class="tag is-info is-light mr-2">{$t('policies.trash_on_delete')}</span>
                {/if}
              </div>
              <div class="filters">
                <span class="muted">{$t('policies.include_label')}</span>
                <code>{p.filters?.include?.join(', ') || $t('common.none')}</code>
                <span class="muted ml-2">{$t('policies.exclude_label')}</span>
                <code>{p.filters?.exclude?.join(', ') || $t('common.none')}</code>
              </div>
            </div>
            <div class="right">
              <button class="button is-small is-light" type="button" on:click={() => duplicatePolicy(p)}>
                <Duplicate size={14} class="mr-1" /> {$t('actions.duplicate')}
              </button>
              <button class="button is-small is-light ml-2" type="button" on:click={() => openEdit(p)}>
                <Edit size={14} class="mr-1" /> {$t('actions.edit')}
              </button>
              <button class="button is-small is-danger is-light ml-2" type="button" on:click={() => askDelete(p)}>
                <Trash size={14} class="mr-1" /> {$t('actions.delete')}
              </button>
            </div>
          </div>
          <hr />
        {/each}
      </div>
    {/if}
  </div>
</section>


{#if showEditor && editingPolicy}
  <div class="modal is-active" role="dialog" aria-modal="true" aria-label={$t('policies.editor_aria')}>
    
    <button class="modal-background" type="button" on:click={closeEditor} aria-label={$t('actions.close')}></button>
    <div class="modal-card">
      <header class="modal-card-head">
        <p class="modal-card-title">{editingId ? $t('policies.edit_title') : $t('policies.new_title')}</p>
        <button class="delete" aria-label={$t('actions.close')} on:click={closeEditor} type="button"></button>
      </header>
      <section class="modal-card-body">
        <div class="field">
          <label class="label" for="policy-name">{$t('policies.name_label')}</label>
          <input id="policy-name" class="input" bind:value={editingName} placeholder={$t('policies.name_placeholder')} />
        </div>
        
        <PolicyEditor bind:policy={editingPolicy} />
      </section>
      <footer class="modal-card-foot">
        <button class="button" type="button" on:click={closeEditor}>{$t('actions.cancel')}</button>
        <button class="button is-primary" type="button" on:click={savePolicy}>
          <Save size={14} class="mr-1" /> {$t('actions.save')}
        </button>
      </footer>
    </div>
  </div>
{/if}


{#if showConfirmDelete && toDelete}
  <div class="modal is-active" role="dialog" aria-modal="true" aria-label={$t('policies.delete_aria')}>
    
    <button class="modal-background" type="button" on:click={cancelDelete} aria-label={$t('actions.close')}></button>
    <div class="modal-card">
      <header class="modal-card-head">
        <p class="modal-card-title">{$t('policies.delete_title')}</p>
        <button class="delete" aria-label={$t('actions.close')} on:click={cancelDelete} type="button"></button>
      </header>
      <section class="modal-card-body">
        <p>{$t('policies.delete_message')}</p>
        <p class="is-size-7 has-text-grey mt-2">{$t('policies.delete_hint')}</p>
      </section>
      <footer class="modal-card-foot">
        <button class="button" type="button" on:click={cancelDelete}>{$t('actions.cancel')}</button>
        <button class="button is-danger" type="button" on:click={confirmDelete}>{$t('actions.delete')}</button>
      </footer>
    </div>
  </div>
{/if}

<style>
  .list .row {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 12px;
    align-items: center;
    padding: 6px 0;
  }
  .name { font-weight: 700; margin-bottom: 6px; }
  .filters { margin-top: 6px; }
  .muted { opacity: .7; margin-right: 6px; }
  hr { border-color: rgba(255,255,255,.06); }
</style>
