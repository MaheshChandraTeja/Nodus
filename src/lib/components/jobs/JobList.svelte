<script lang="ts">
  import Icon from '@/lib/components/common/Icon.svelte';
  import EmptyState from '@/lib/components/common/EmptyState.svelte';
  import { Commands, DB, listJobsExpanded } from '@/lib/api/tauri';
  import { Link } from 'svelte-routing';
  import { onMount } from 'svelte';
  import { t } from 'svelte-i18n';

  
  type Endpoint = { id: string; name: string; kind?: string; config?: any };
  type PolicyObj = { id?: string; mode?: string; checksum?: string };

  
  
  
  type Job = {
    id: string;
    name: string;
    source: string;           
    destination: string;      
    policy?: string | PolicyObj | null;
    enabled: boolean;
    last_run_id?: string | null;
    updated_at?: string | null;
    
    source_ep?: Endpoint | null;
    dest_ep?: Endpoint | null;
  };

  
  function isPolicy(o: unknown): o is PolicyObj {
    return !!o && typeof o === 'object';
  }

  let jobs: Job[] = [];
  let loading = true;
  let error: string | null = null;

  onMount(async () => {
    try {
      
      const expanded = await listJobsExpanded().catch(() => null);
      if (Array.isArray(expanded) && expanded.length) {
        jobs = expanded as Job[];
      } else {
        
        const res = await DB.query<any>(`
          SELECT *, id FROM jobs
          ORDER BY updated_at DESC
        `, {});
        const rows = Array.isArray(res) ? (res[0] ?? []) : (res ?? []);
        jobs = rows.map((r: any): Job => ({
          id: r.id ?? r?.id?.toString?.() ?? '',
          name: r.name,
          source: r.source,
          destination: r.destination,
          policy: r.policy ?? null,
          enabled: !!r.enabled,
          last_run_id: r.last_run_id ?? null,
          updated_at: r.updated_at ?? null,
          
          source_ep: null,
          dest_ep: null,
        }));
      }
    } catch (e: any) {
      error = e?.message ?? String(e);
    } finally {
      loading = false;
    }
  });

  function run(j: Job) {
    Commands.jobsRun({ job_id: j.id, dry_run: false })
      .catch(err => {
        const msg = err?.message ?? String(err);
        alert($t('jobs.run_failed_alert', { values: { message: msg } }));
      });
  }
</script>

<div class="mb-4 is-flex is-justify-content-space-between is-align-items-center">
  <h2 class="title is-5">{$t('jobs.title')}</h2>
  <div class="buttons">
    <Link to="/jobs/new" class="button is-primary">
      <span class="icon"><Icon name="Plus" size={16} /></span>
      <span>{$t('actions.new_job')}</span>
    </Link>
  </div>
</div>

{#if loading}
  <div class="box">{$t('common.loading')}</div>
{:else if error}
  <div class="notification is-danger is-light">{error}</div>
{:else if !jobs.length}
  <EmptyState title={$t('jobs.empty_title')} description={$t('jobs.empty_body')} />
{:else}
  <div class="box">
    <table class="table is-fullwidth is-striped">
      <thead>
        <tr>
          <th>{$t('jobs.table.name')}</th>
          <th>{$t('jobs.table.source_dest')}</th>
          <th>{$t('jobs.table.policy')}</th>
          <th>{$t('jobs.table.status')}</th>
          <th style="width:220px">{$t('jobs.table.actions')}</th>
        </tr>
      </thead>
      <tbody>
        {#each jobs as j}
          <tr>
            <td><strong>{j.name}</strong></td>

            <td>
              {#if j.source_ep?.name && j.dest_ep?.name}
                <span class="tag is-dark is-light">{j.source_ep.name}</span>
                <span class="mx-2">{$t('common.arrow')}</span>
                <span class="tag is-dark is-light">{j.dest_ep.name}</span>
              {:else}
                
                <span class="tag is-info is-light">{j.source}</span>
                <span class="mx-2">{$t('common.arrow')}</span>
                <span class="tag is-info is-light">{j.destination}</span>
              {/if}
            </td>

            <td>
              {#if j.policy == null}
                <span class="tag is-warning is-light">{$t('jobs.policy.none')}</span>
              {:else if typeof j.policy === 'string'}
                <span class="tag is-light">{$t('jobs.policy.id')} {j.policy}</span>
              {:else if isPolicy(j.policy)}
                {#if j.policy.mode}<span class="tag is-light">{$t('jobs.policy.mode')} {j.policy.mode}</span>{/if}
                {#if j.policy.checksum}<span class="tag is-light ml-1">{$t('jobs.policy.checksum')} {j.policy.checksum}</span>{/if}
              {:else}
                <span class="tag is-light">{$t('jobs.policy.unknown')}</span>
              {/if}
            </td>

            <td>
              {#if j.enabled}
                <span class="tag is-success is-light">{$t('jobs.status.enabled')}</span>
              {:else}
                <span class="tag is-light">{$t('jobs.status.disabled')}</span>
              {/if}
            </td>

            <td>
              <button class="button is-small" type="button" on:click={() => run(j)}>{$t('actions.run')}</button>
              <Link class="button is-small is-light ml-2" to={"/jobs/" + j.id}>{$t('actions.edit')}</Link>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{/if}
