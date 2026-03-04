<script lang="ts">
  import ScanAction from '@/lib/components/jobs/actions/ScanAction.svelte';
  import PlanAction from '@/lib/components/jobs/actions/PlanAction.svelte';
  import RunAction  from '@/lib/components/jobs/actions/RunAction.svelte';
  import { t } from 'svelte-i18n';

  type Endpoint = { id: string; name: string; kind?: string; config?: any };
  type PolicyObj = { id?: string; mode?: string; checksum?: string };

  type JobCardJob = {
    id: string;
    name: string;
    description?: string | null;

    source?: string;
    destination?: string;

    source_ep?: Endpoint | null;
    dest_ep?: Endpoint | null;

    policy?: string | PolicyObj | null;

    enabled?: boolean;
    last_run_id?: string | null;
    updated_at?: string | null;
  };

  export let job: JobCardJob;

  const cap = (s?: string) => (s ? s[0].toUpperCase() + s.slice(1) : '');
  const epName = (ep?: Endpoint | null) => ep?.name ?? null;
  const epKind = (ep?: Endpoint | null) => ep?.kind ? cap(ep.kind) : null;
  const epPath = (ep?: Endpoint | null) => ep?.config?.path ?? null;

  const srcName = () => epName(job.source_ep) ?? job.source ?? $t('common.none');
  const dstName = () => epName(job.dest_ep) ?? job.destination ?? $t('common.none');

  function isPolicy(o: unknown): o is PolicyObj {
    return !!o && typeof o === 'object';
  }

  let status: 'scan' | 'plan' | 'run' | '' = '';
  let note = '';
  let noteErr = false;

  const statusLabel = (s: typeof status) =>
    s ? $t(`jobs.action.${s}`) : '';

  function onScanStarted() {
    status = 'scan';
    note = $t('jobs.scan.starting');
    noteErr = false;
  }
  function onScanDone(e: CustomEvent<{ result: any }>) {
    status = 'scan';
    const r = e.detail?.result ?? {};
    const files = r.objectsDiscovered ?? r.files;
    note =
      typeof files === 'number'
        ? $t('jobs.scan.inventoried', { values: { count: files } })
        : $t('jobs.scan.complete');
  }
  function onScanError(e: CustomEvent<{ message: string }>) {
    status = 'scan';
    noteErr = true;
    note = e.detail?.message ?? $t('jobs.scan.failed');
  }

  function onPlanStarted() {
    status = 'plan';
    note = $t('jobs.plan.starting');
    noteErr = false;
  }
  function onPlanDone(e: CustomEvent<{ summary: string }>) {
    status = 'plan';
    note = e.detail?.summary ?? $t('jobs.plan.ready');
  }
  function onPlanError(e: CustomEvent<{ message: string }>) {
    status = 'plan';
    noteErr = true;
    note = e.detail?.message ?? $t('jobs.plan.failed');
  }

  function onRunStarted() {
    status = 'run';
    note = $t('jobs.run.queued');
    noteErr = false;
  }
  function onRunProgress(e: CustomEvent<{ stage: string; completedBytes?: number; totalBytes?: number }>) {
    status = 'run';
    const { stage, completedBytes = 0, totalBytes = 0 } = e.detail ?? {};
    const pct = totalBytes > 0 ? Math.floor((100 * completedBytes) / totalBytes) : 0;
    note = $t('jobs.run.progress', { values: { stage, pct } });
  }
  function onRunState(e: CustomEvent<{ state: string }>) {
    status = 'run';
    note = $t('jobs.run.state', { values: { state: e.detail?.state ?? '' } });
  }
  function onRunFinished(e: CustomEvent<{ state: string }>) {
    status = 'run';
    note = $t('jobs.run.finished', { values: { state: e.detail?.state ?? '' } });
  }
  function onRunError(e: CustomEvent<{ message: string }>) {
    status = 'run';
    noteErr = true;
    note = e.detail?.message ?? $t('jobs.run.failed');
  }
</script>

<div class="card">
  <header class="card-header">
    <p class="card-header-title">
      {job.name}
      {#if job.description}
        <span class="has-text-grey is-size-7 ml-2">
          – {job.description}
        </span>
      {/if}
    </p>
  </header>

  <div class="card-content content">
    
    <div class="row">
      <div class="label">{$t('jobs.card.source_label')}</div>
      <div class="value">
        <span class="tag is-light">{srcName()}</span>
        {#if epKind(job.source_ep)}
          <span class="tag is-dark is-light">{epKind(job.source_ep)}</span>
        {/if}
      </div>
      {#if epPath(job.source_ep)}
        <div class="path">{epPath(job.source_ep)}</div>
      {/if}
    </div>

    
    <div class="row mt-2">
      <div class="label">{$t('jobs.card.dest_label')}</div>
      <div class="value">
        <span class="tag is-light">{dstName()}</span>
        {#if epKind(job.dest_ep)}
          <span class="tag is-dark is-light">{epKind(job.dest_ep)}</span>
        {/if}
      </div>
      {#if epPath(job.dest_ep)}
        <div class="path">{epPath(job.dest_ep)}</div>
      {/if}
    </div>

    
    <div class="mt-3">
      <strong>{$t('jobs.card.policy_label')}</strong>
      {#if job.policy == null}
        <span class="tag is-warning is-light ml-1">
          {$t('jobs.card.policy_none')}
        </span>
      {:else if typeof job.policy === 'string'}
        <span class="tag is-light ml-1">
          {$t('jobs.card.policy_id')} {job.policy}
        </span>
      {:else if isPolicy(job.policy)}
        {#if job.policy.mode}
          <span class="tag is-light ml-1">
            {$t('jobs.card.policy_mode')} {job.policy.mode}
          </span>
        {/if}
        {#if job.policy.checksum}
          <span class="tag is-light ml-1">
            {$t('jobs.card.policy_checksum')} {job.policy.checksum}
          </span>
        {/if}
      {:else}
        <span class="tag is-light ml-1">
          {$t('jobs.card.policy_unknown')}
        </span>
      {/if}
    </div>

    {#if status || note}
      <div class="note {noteErr ? 'error' : ''} mt-3">
        <span class="caps">{statusLabel(status)}</span>
        {note}
      </div>
    {/if}
  </div>

  <footer class="card-footer">
    <ScanAction
      jobId={job.id}
      on:started={onScanStarted}
      on:done={onScanDone}
      on:error={onScanError}
    />
    <PlanAction
      jobId={job.id}
      on:started={onPlanStarted}
      on:done={onPlanDone}
      on:error={onPlanError}
    />
    <RunAction
      jobId={job.id}
      on:started={onRunStarted}
      on:progress={onRunProgress}
      on:state={onRunState}
      on:finished={onRunFinished}
      on:error={onRunError}
    />
  </footer>
</div>

<style>
  .row {
    display: grid;
    grid-template-columns: 72px 1fr;
    column-gap: 10px;
    row-gap: 6px;
    align-items: start;
  }

  .label {
    grid-column: 1;
    font-weight: 600;
    opacity: 0.8;
    padding-top: 6px;
    white-space: nowrap;
  }

  .value {
    grid-column: 2;
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    min-width: 0;
  }

  .path {
    grid-column: 2;
    opacity: 0.6;
    font-size: 0.85rem;
    line-height: 1.25;
    word-break: break-word;
    overflow-wrap: anywhere;
  }

  .note {
    padding: 8px 12px;
    border-top: 1px solid rgba(255, 255, 255, 0.06);
    font-size: 0.85rem;
  }

  .note.error {
    color: #ffb4b4;
    border-top-color: rgba(255, 100, 100, 0.25);
  }

  .caps {
    text-transform: uppercase;
    opacity: 0.7;
    font-weight: 700;
    margin-right: 6px;
    font-size: 0.75rem;
  }
</style>
