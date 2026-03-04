<script lang="ts">
  import type { Policy } from '@/lib/types/policy';
  import { t } from 'svelte-i18n';

  export let policy: Policy;

  const modes: Array<{ value: Policy['mode']; labelKey: string }> = [
    { value: 'mirror',        labelKey: 'policies.modes.mirror' },
    { value: 'one_way',       labelKey: 'policies.modes.one_way' },
    { value: 'bidirectional', labelKey: 'policies.modes.bidirectional' },
  ];

  let includeText = policy.filters.include.join(', ');
  let excludeText = policy.filters.exclude.join(', ');

  function onIncludeChange(e: Event) {
    includeText = (e.target as HTMLInputElement).value;
    policy.filters.include = includeText.split(',')
      .map(s => s.trim())
      .filter(Boolean);
  }

  function onExcludeChange(e: Event) {
    excludeText = (e.target as HTMLInputElement).value;
    policy.filters.exclude = excludeText.split(',')
      .map(s => s.trim())
      .filter(Boolean);
  }
</script>

<div class="box">
  <div class="field">
    <label class="label" for="mode">{$t('policies.mode_label')}</label>
    <div class="control">
      <div class="select is-fullwidth">
        <select id="mode" bind:value={policy.mode}>
          {#each modes as m}
            <option value={m.value}>{$t(m.labelKey)}</option>
          {/each}
        </select>
      </div>
    </div>
  </div>

  <div class="field is-grouped">
    <label class="checkbox mr-4">
      <input type="checkbox" bind:checked={policy.no_delete_on_source_delete} />
      {$t('policies.keep_on_source_delete')}
    </label>
    <label class="checkbox">
      <input type="checkbox" bind:checked={policy.trash_on_delete} />
      {$t('policies.trash_on_delete')}
    </label>
  </div>

  <div class="field">
    <label class="label" for="checksum">{$t('policies.checksum_label')}</label>
    <div class="control">
      <div class="select">
        <select id="checksum" bind:value={policy.checksum}>
          <option value="blake3">{$t('policies.checksum.blake3')}</option>
        </select>
      </div>
    </div>
  </div>

  <div class="field">
    <label class="label" for="include">{$t('policies.include_globs')}</label>
    <input
      id="include"
      class="input"
      placeholder={$t('policies.include_placeholder')}
      value={includeText}
      on:input={onIncludeChange}
    />
  </div>

  <div class="field">
    <label class="label" for="exclude">{$t('policies.exclude_globs')}</label>
    <input
      id="exclude"
      class="input"
      placeholder={$t('policies.exclude_placeholder')}
      value={excludeText}
      on:input={onExcludeChange}
    />
  </div>
</div>
