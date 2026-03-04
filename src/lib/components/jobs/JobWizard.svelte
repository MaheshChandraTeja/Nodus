<script lang="ts">
  import { onMount } from 'svelte';
  import type { Policy } from '@/lib/types/policy';
  import { DB, normalizePolicy } from '@/lib/api/tauri';
  import PolicyEditor from '@/lib/components/jobs/PolicyEditor.svelte';
  import { t } from 'svelte-i18n';

  
  let newPolicy: Policy = {
    mode: 'mirror',
    no_delete_on_source_delete: false,
    trash_on_delete: true,
    checksum: 'blake3',
    filters: { include: ['**/*'], exclude: ['.git/**', 'node_modules/**'] }
  };

  type Endpoint = { id: string; name: string; kind: string; config: any };

  let step = 1;
  let name = '';
  let description = '';
  let endpoints: Endpoint[] = [];
  let source = '';
  let destination = '';
  let policies: any[] = [];
  let policyId: string | null = null;
  let policyName = '';
  let busy = false;
  let error: string | null = null;

  $: if (!policyName) policyName = $t('policies.new_policy_name');

  
  async function load() {
    try {
      const e = await DB.query<any>('SELECT id, name, kind, config FROM endpoints ORDER BY name', []);
      endpoints = (e?.[0] ?? []).map((r: any) => ({
        id: r.id ?? r?.id?.toString?.(),
        name: r.name,
        kind: r.kind,
        config: typeof r.config === 'string' ? ((): any => { try { return JSON.parse(r.config); } catch { return r.config; } })() : r.config
      }));

      const p = await DB.query<any>('SELECT *, id FROM policies ORDER BY updated_at DESC', []);
      policies = (p?.[0] ?? []).map((r: any) => ({
        id: r.id ?? r?.id?.toString?.(),
        name: r.name ?? $t('policies.unnamed'),
        ...normalizePolicy(r)
      }));
    } catch (err: any) {
      error = err?.message ?? String(err);
    }
  }

  onMount(load);

  
  async function resolvePolicyForJob(): Promise<{ policyId: string | null }> {
    
    if (policyId) {
      const res = await DB.query<any>('SELECT * FROM policies WHERE id = ?', [policyId]);
      const row = res?.[0]?.[0];
      if (!row) throw new Error($t('policies.selected_not_found'));
      return { policyId };
    }

    
    const createdRes = await DB.query<any>('CREATE policies CONTENT $data RETURN *', { data: { name: policyName || $t('policies.new_policy_name'), ...newPolicy } });
    const created = createdRes?.[0]?.[0];
    const createdId: string | undefined = created?.id ?? created?.id?.toString?.();
    return { policyId: createdId ?? null };
  }

  
  async function createJob() {
    error = null; busy = true;
    try {
      const { policyId: polId } = await resolvePolicyForJob();
      const now = new Date().toISOString();

      const res = await DB.query<any>('CREATE jobs CONTENT $data RETURN *', {
        data: {
          name,
          description,
          source,
          destination,
          enabled: true,
          created_at: now,
          updated_at: now,
          
          policy: polId ?? null
        }
      });

      const row = res?.[0]?.[0];
      step = 4;
      return row?.id ?? row?.id?.toString?.();
    } catch (e: any) {
      error = e?.message ?? String(e);
    } finally {
      busy = false;
    }
  }
</script>

<div class="box">
  <nav class="steps">
    <div class="step" class:is-active={step === 1}>{$t('jobs.steps.basics')}</div>
    <div class="step" class:is-active={step === 2}>{$t('jobs.steps.endpoints')}</div>
    <div class="step" class:is-active={step === 3}>{$t('jobs.steps.policy')}</div>
    <div class="step" class:is-active={step === 4}>{$t('jobs.steps.done')}</div>
  </nav>

  {#if step === 1}
    <div class="field">
      <label class="label" for="job-name">{$t('jobs.fields.name')}</label>
      <input id="job-name" class="input" bind:value={name} placeholder={$t('jobs.placeholders.name')} />
    </div>
    <div class="field">
      <label class="label" for="job-desc">{$t('jobs.fields.description')}</label>
      <textarea id="job-desc" class="textarea" rows="2" bind:value={description} placeholder={$t('jobs.placeholders.description_optional')} />
    </div>
    <div class="buttons is-right">
      <button class="button is-primary" on:click={() => step = 2} disabled={!name}>{$t('actions.next')}</button>
    </div>
  {/if}

  {#if step === 2}
    <div class="columns">
      <div class="column">
        <label class="label" for="job-src">{$t('jobs.fields.source_endpoint')}</label>
        <div class="select is-fullwidth">
          <select id="job-src" bind:value={source}>
            <option value="" disabled>{$t('jobs.select_source')}</option>
            {#each endpoints as e}<option value={e.id}>{e.name} - {e.kind}</option>{/each}
          </select>
        </div>
      </div>
      <div class="column">
        <label class="label" for="job-dst">{$t('jobs.fields.destination_endpoint')}</label>
        <div class="select is-fullwidth">
          <select id="job-dst" bind:value={destination}>
            <option value="" disabled>{$t('jobs.select_destination')}</option>
            {#each endpoints as e}<option value={e.id}>{e.name} - {e.kind}</option>{/each}
          </select>
        </div>
      </div>
    </div>
    <div class="buttons is-right">
      <button class="button" on:click={() => step = 1}>{$t('actions.back')}</button>
      <button class="button is-primary" on:click={() => step = 3} disabled={!source || !destination}>{$t('actions.next')}</button>
    </div>
  {/if}

  {#if step === 3}
    <div class="field">
      <label class="label" for="job-policy">{$t('jobs.use_existing_policy')}</label>
      <div class="select is-fullwidth">
        <select id="job-policy" bind:value={policyId}>
          <option value="">{$t('policies.new_policy_option')}</option>
          {#each policies as p}<option value={p.id}>{p.name} - {p.mode} - {$t('policies.checksum_label')}={p.checksum}</option>{/each}
        </select>
      </div>
    </div>

    {#if !policyId}
      <div class="field">
        <label class="label" for="job-policy-name">{$t('policies.name_label')}</label>
        <input id="job-policy-name" class="input" bind:value={policyName} placeholder={$t('policies.name_placeholder')} />
      </div>
      <PolicyEditor bind:policy={newPolicy} />
    {/if}

    {#if error}
      <div class="notification is-danger is-light mt-3">{error}</div>
    {/if}

    <div class="buttons is-right">
      <button class="button" on:click={() => step = 2}>{$t('actions.back')}</button>
      <button class="button is-success" on:click={createJob} disabled={busy || !name || !source || !destination}>
        {#if busy}<span class="loader mr-2"></span>{/if}
        {$t('actions.create_job')}
      </button>
    </div>
  {/if}

  {#if step === 4}
    <div class="notification is-success is-light">
      <strong>{$t('jobs.created_title')}</strong> {$t('jobs.created_body')}
    </div>
  {/if}
</div>

<style>
  .steps { display: flex; gap: 10px; margin-bottom: 12px; }
  .step { padding: 6px 10px; border-radius: 8px; background: rgba(255,255,255,.06); }
  .step.is-active { background: rgba(33,201,151,.15); }
  .loader { width: 14px; height: 14px; border: 2px solid rgba(255,255,255,.3); border-top-color: white; border-radius: 50%; display: inline-block; animation: spin .8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
</style>
