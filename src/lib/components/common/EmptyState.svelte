<script lang="ts">
  import Icon from '@/lib/components/common/Icon.svelte';
  import { t } from 'svelte-i18n';

  export let icon: string | null = null;
  export let title: string | undefined;
  export let description: string | undefined;
  export let tight = false;

  $: if (!title) title = $t('empty.title');
  $: if (!description) description = $t('empty.desc');
</script>

<section class="empty-state">
  <div class="empty-card box" class:tight>
    <h2 class="title is-5">{title}</h2>
    {#if description}
      <p class="subtitle is-7">{description}</p>
    {/if}
    <div class="actions">
      <slot name="actions" />
    </div>
  </div>
</section>

<style>
  .empty-state {
    display: grid;
    place-items: center;
    min-height: 38vh;
  }
  .empty-card {
    text-align: center;
    max-width: 560px;
    width: 100%;
    background: rgba(255,255,255,0.03);
    border-radius: 14px;
    border: 1px solid rgba(255,255,255,0.06);
    padding: 28px 24px;
  }
  .empty-card.tight { padding: 16px; }
  .actions { margin-top: 12px; display: inline-flex; gap: 10px; flex-wrap: wrap; justify-content: center; }
</style>

<div class="empty {tight ? 'is-tight' : ''}">
  {#if icon}<Icon name={icon} />{/if}
  {#if title}<h3 class="title is-5">{title}</h3>{/if}
  {#if description}<p class="content is-size-7">{description}</p>{/if}
  <slot />
</div>
