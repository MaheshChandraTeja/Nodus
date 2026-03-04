<script lang="ts">
  import { onMount } from 'svelte';
  import JobCard from '@/lib/components/dashboard/JobCard.svelte';
  import ActivityStream from '@/lib/components/dashboard/ActivityStream.svelte';
  import { listJobsExpanded, Events } from '@/lib/api/tauri';
  import { _ as t } from 'svelte-i18n';

  let jobs: any[] = [];
  let loading = true;
  let err: string | null = null;

  async function load() {
    loading = true;
    err = null;
    try {
      jobs = await listJobsExpanded(); 
    } catch (e: any) {
      err = e?.message ?? String(e);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    load();

    
    const unsubs: Array<() => void> = [];
    Events.onJobState(() => load()).then((u) => unsubs.push(u));
    Events.onJobProgress(() => load()).then((u) => unsubs.push(u));
    return () => {
      unsubs.forEach((u) => u && u());
    };
  });
</script>

<section class="section">
  <div class="container">
    <div class="columns">
      <div class="column is-two-thirds">
        <h1 class="title is-4">{$t('jobs.title')}</h1>

        {#if loading}
          <progress class="progress is-small is-info" max="100">{$t('common.loading')}</progress>
        {:else if err}
          <div class="notification is-danger is-light">{err}</div>
        {:else if jobs.length === 0}
          <div class="box has-text-centered">
            <p>{$t('jobs.empty_title')}</p>
            <a class="button is-primary mt-2" href="/jobs/new">{$t('jobs.create_job')}</a>
          </div>
        {:else}
          <div class="columns is-multiline">
            {#each jobs as job (job.id ?? job._key)}
              <div class="column is-half">
                <JobCard {job} />
              </div>
            {/each}
          </div>
        {/if}
      </div>

      <div class="column">
        <ActivityStream />
      </div>
    </div>
  </div>
</section>
