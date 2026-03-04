<script lang="ts">
  import type { NavItem } from '@/lib/router';
  import { groupedNav } from '@/lib/router';
  import { Link } from 'svelte-routing';
  import * as LucideNS from 'lucide-svelte';
  import type { ComponentType } from 'svelte';
  import { _ as t } from 'svelte-i18n';

  export let sidebarOpen = true;
  export let routes: NavItem[] | undefined;

  const linkProps = (params: { isCurrent: boolean; isPartiallyCurrent: boolean }) => {
    const active = params.isCurrent || params.isPartiallyCurrent;
    return {
      class: active ? 'is-active' : '',
      'aria-current': active ? 'page' : undefined
    };
  };

  function groupRoutes(list: NavItem[]): Record<string, NavItem[]> {
    const groups: Record<string, NavItem[]> = {};
    for (const r of list) {
      const g = r.group ?? 'general';
      (groups[g] ||= []).push(r);
    }
    return groups;
  }

  $: groups = routes && routes.length ? groupRoutes(routes) : groupedNav();

  const toPascal = (s: string) =>
    s
      .replace(/[_\-\s]+/g, ' ')
      .trim()
      .split(' ')
      .map((w) => (w ? w[0].toUpperCase() + w.slice(1) : ''))
      .join('');

  const ICONS = LucideNS as unknown as Record<string, ComponentType | undefined>;

  function getIcon(name?: string): ComponentType | null {
    if (!name) return null;
    const pascal = toPascal(name);
    return ICONS[name] ?? ICONS[pascal] ?? null;
  }
</script>

<aside class="menu aside" class:is-hidden-mobile={!sidebarOpen}>
  {#each Object.entries(groups) as [group, items]}
    <p class="menu-label">{$t(`nav_group.${group}`)}</p>
    <ul class="menu-list">
      {#each items as r}
        <li>
          <Link to={r.path && r.path.length ? r.path : '/'} getProps={linkProps}>
            <span class="icon">
              {#if r.icon}
                {#if getIcon(r.icon)}
                  <svelte:component this={getIcon(r.icon)} size={16} />
                {/if}
              {/if}
            </span>
            <span>{$t(r.titleKey)}</span>
          </Link>
        </li>
      {/each}
    </ul>
  {/each}
</aside>

<style>
  .aside {
    height: calc(100vh - 52px);
    position: sticky;
    top: 52px;
    padding: 12px 12px 24px 12px;
    overflow: auto;
  }

  
  .menu-list a {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .menu-list .icon {
    width: 18px;
    height: 18px;
    flex: 0 0 18px;
  }
</style>
