<script lang="ts">
  import JobWizard from '@/lib/components/jobs/JobWizard.svelte';
  import { t } from 'svelte-i18n';
</script>

<section class="section">
  <div class="container">
    <h1 class="title is-4">{$t('jobs.new_title')}</h1>
    <JobWizard />
  </div>
</section>
