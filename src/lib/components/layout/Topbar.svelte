<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import { Search, Sun, Moon, Play, ArrowRight } from 'lucide-svelte';
  import { _ as t, locale } from 'svelte-i18n';
  import { app, type Theme } from '@/lib/stores/app';
  import { setLocaleSafe, SUPPORTED_LOCALES } from '@/lib/stores/i18n';

  const dispatch = createEventDispatcher();

  let q = '';
  let dark = true;

  $: {
    const preferDark = window.matchMedia?.('(prefers-color-scheme: dark)').matches ?? true;
    const theme = $app.theme as Theme;
    dark = theme === 'dark' || (theme === 'system' && preferDark);
  }

  function toggleSidebar() {
    dispatch('toggle-sidebar');
  }

  function toggleTheme() {
    const next: Theme = dark ? 'light' : 'dark';
    app.setTheme(next);
  }

  function runQuickSync() {
    console.info('[Nodus] Quick Sync clicked');
  }

  function onChangeLocale(e: Event) {
    const select = e.target as HTMLSelectElement;
    setLocaleSafe(select.value);
    app.setLocale(select.value);
  }

  function onSearch() {
    console.log('search', q);
  }
</script>

<nav class="navbar is-dark" aria-label="main navigation">
  <div class="navbar-brand">
    <button
      class="button is-dark is-small ml-2"
      on:click={toggleSidebar}
      aria-label={$t('actions.toggle_sidebar')}
      type="button"
    >
      <span class="icon"><ArrowRight size="18" /></span>
    </button>

    <a class="navbar-item has-text-weight-semibold" href="/" aria-label={$t('app.name')}>
      {$t('app.name')}
    </a>
  </div>

  <div class="navbar-menu is-active">
    <div class="navbar-start">
      <div class="navbar-item">
        <div class="field has-addons">
          <p class="control has-icons-left is-expanded">
            <input
              class="input is-rounded"
              type="search"
              bind:value={q}
              placeholder={$t('app.search_placeholder')}
              aria-label={$t('app.search_placeholder')}
            />
            <span class="icon is-left" aria-hidden="true"><Search size="16" /></span>
          </p>
          <p class="control">
            <button class="button is-primary" on:click={onSearch} type="button">
              {$t('actions.search')}
            </button>
          </p>
        </div>
      </div>
    </div>

    <div class="navbar-end">
      <div class="navbar-item buttons">
        <div class="select is-small" aria-label={$t('actions.select_language')}>
          <select on:change={onChangeLocale} bind:value={$locale}>
            {#each SUPPORTED_LOCALES as l}
              <option value={l}>{l.toUpperCase()}</option>
            {/each}
          </select>
        </div>

        <button
          class="button is-small"
          on:click={toggleTheme}
          aria-label={$t('actions.toggle_theme')}
          type="button"
        >
          {#if dark}<Sun size="16" />{:else}<Moon size="16" />{/if}
        </button>

        <button
          class="button is-success is-small"
          on:click={runQuickSync}
          aria-label={$t('actions.run_quick_sync')}
          type="button"
        >
          <span class="icon" aria-hidden="true"><Play size="16" /></span>
          <span>{$t('actions.sync')}</span>
        </button>
      </div>
    </div>
  </div>
</nav>

<style>
  .navbar-item .input { width: 360px; }
  @media (max-width: 800px) {
    .navbar-item .input { width: 220px; }
  }
</style>
