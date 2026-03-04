<script lang="ts">
  import * as Lucide from 'lucide-svelte';
  import type { ComponentType } from 'svelte';

  export let name: string;
  export let size: number = 16;
  export let className = '';
  export let title: string | undefined = undefined;

  const toPascal = (s: string) =>
    s.replace(/[_\-\s]+/g, ' ').trim().split(' ')
      .map(w => (w ? w[0].toUpperCase() + w.slice(1) : ''))
      .join('');

  const ICONS = Lucide as unknown as Record<string, ComponentType | undefined>;
  $: Icon = ((): ComponentType | null => {
    if (!name) return null;
    const pascal = toPascal(name);
    return ICONS[name] ?? ICONS[pascal] ?? null;
  })();
</script>

{#if Icon}
  <svelte:component
    this={Icon}
    size={size}
    class={className}
    role="img"
    aria-label={title}
    aria-hidden={title ? undefined : true}
  />
{:else}
  <span class="icon-fallback" aria-hidden="true" />
{/if}

<style>
  .icon-fallback { display: inline-block; width: 1em; height: 1em; }
</style>
