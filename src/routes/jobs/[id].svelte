<script lang="ts">
  import { onMount } from 'svelte';
  import { DB, sqlRows, listJobsExpanded, normalizePolicy } from '@/lib/api/tauri';
  import { t } from 'svelte-i18n';

  export let id: string;

  let job: any = null;
  let endpoints: any[] = [];
  let policies: any[] = [];
  let error: string | null = null;
  let saving = false;

  
  let srcId = '';
  let destId = '';
  let polId = '';

  function looksLikeJson(s: string): boolean {
    const t = s.trim();
    return (t.startsWith('{') && t.endsWith('}')) || (t.startsWith('[') && t.endsWith(']'));
  }

  onMount(async () => {
    try {
      
      const list = await listJobsExpanded();
      job = list.find((j: any) => j.id === id) ?? null;
      if (!job) throw new Error($t('jobs.not_found'));

      
      endpoints = await sqlRows('SELECT id, name, kind FROM endpoints ORDER BY name');

      
      const [polRows] = await DB.query('SELECT *, id FROM policies ORDER BY updated_at DESC', []);
      policies = (polRows ?? []).map(normalizePolicy).map((p: any, i: number) => ({
        ...p,
        id: polRows[i]?.id ?? polRows[i]?.id?.toString?.(),
        name: polRows[i]?.name ?? $t('policies.unnamed')
      }));

      
      srcId  = job.source_ep?.id ?? job.source ?? job.src_endpoint_id ?? '';
      destId = job.dest_ep?.id   ?? job.destination ?? job.dest_endpoint_id ?? '';
      if (job.policy && typeof job.policy === 'object' && job.policy.id) {
        polId = job.policy.id;
      } else if (typeof job.policy === 'string' && !looksLikeJson(job.policy)) {
        polId = job.policy;
      } else {
        polId = '';
      }
    } catch (e: any) {
      error = e?.message ?? String(e);
    }
  });

  async function save() {
    try {
      saving = true; error = null;

      await DB.query(
        `UPDATE jobs
           SET name=?,
               description=?,
               source=?,
               destination=?,
               policy=?,
               updated_at=datetime('now')
         WHERE id=?`,
        [job.name, job.description ?? '', srcId, destId, polId || null, id]
      );

      
      job.source_ep = endpoints.find(e => e.id === srcId) ?? null;
      job.dest_ep   = endpoints.find(e => e.id === destId) ?? null;
      job.policy    = polId || null;

      history.back();
    } catch (e: any) {
      error = e?.message ?? String(e);
    } finally {
      saving = false;
    }
  }
</script>

<section class="section">
  <div class="container">
    <h1 class="title is-4">{$t('jobs.edit_title')}</h1>
    {#if error}<div class="notification is-danger is-light">{error}</div>{/if}
    {#if job}
      <div class="box">
        <div class="field">
          <label class="label" for="job-name">{$t('jobs.fields.name')}</label>
          <input id="job-name" class="input" bind:value={job.name} />
        </div>

        <div class="field">
          <label class="label" for="job-desc">{$t('jobs.fields.description')}</label>
          <textarea
            id="job-desc"
            class="textarea"
            rows="2"
            bind:value={job.description}
            placeholder={$t('jobs.placeholders.description_optional')}
          ></textarea>
        </div>

        <div class="columns">
          <div class="column">
            <label class="label" for="job-source">{$t('jobs.fields.source_endpoint')}</label>
            <div class="select is-fullwidth">
              <select id="job-source" bind:value={srcId}>
                <option value="">{$t('actions.select')}</option>
                {#each endpoints as e (e.id)}<option value={e.id}>{e.name}</option>{/each}
              </select>
            </div>
          </div>
          <div class="column">
            <label class="label" for="job-dest">{$t('jobs.fields.destination_endpoint')}</label>
            <div class="select is-fullwidth">
              <select id="job-dest" bind:value={destId}>
                <option value="">{$t('actions.select')}</option>
                {#each endpoints as e (e.id)}<option value={e.id}>{e.name}</option>{/each}
              </select>
            </div>
          </div>
        </div>

        <div class="field">
          <label class="label" for="job-policy">{$t('jobs.fields.policy')}</label>
          <div class="select is-fullwidth">
            <select id="job-policy" bind:value={polId}>
              <option value="">{$t('actions.select')}</option>
              {#each policies as p (p.id)}<option value={p.id}>{p.name} - {p.mode} - {p.checksum}</option>{/each}
            </select>
          </div>
        </div>

        <div class="buttons">
          <a class="button" href="/jobs">{$t('actions.cancel')}</a>
          <button class="button is-primary" on:click|preventDefault={save} disabled={saving}>
            {saving ? $t('actions.saving') : $t('actions.save')}
          </button>
        </div>
      </div>
    {/if}
  </div>
</section>
