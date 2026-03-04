<script lang="ts">
  import Icon from '@/lib/components/common/Icon.svelte';
  import { app, type Theme } from '@/lib/stores/app';
  import { setLocaleSafe } from '@/lib/stores/i18n';
  import { locale, t } from 'svelte-i18n';
  import { Logging, isTauri } from '@/lib/api/tauri';

  const themes: Array<{ id: Theme }> = [
    { id: 'dark' },
    { id: 'light' },
    { id: 'system' }
  ];

  const locales = [
    { id: 'en', label: 'English' },
    { id: 'fr', label: 'Français' },
    { id: 'hi', label: 'हिन्दी' },
    { id: 'zh', label: '中文' },
    { id: 'es', label: 'Español' },
    { id: 'ru', label: 'Русский' },
    { id: 'de', label: 'Deutsch' },
    { id: 'ja', label: '日本語' },
    { id: 'te', label: 'తెలుగు' },
    { id: 'ta', label: 'தமிழ்' }
  ];

  let clearBusy = false;
  let clearError: string | null = null;

  function onThemeChange(e: Event) {
    const select = e.target as HTMLSelectElement;
    app.setTheme(select.value as Theme);
  }

  function onLocaleChange(e: Event) {
    const select = e.target as HTMLSelectElement;
    setLocaleSafe(select.value);
    app.setLocale(select.value);
  }

  function onSidebarToggle(e: Event) {
    const input = e.target as HTMLInputElement;
    app.setSidebarOpen(input.checked);
  }

  async function clearLogs() {
    clearBusy = true;
    clearError = null;
    try {
      await Logging.clear();
    } catch (e: any) {
      clearError = e?.message ?? String(e);
    } finally {
      clearBusy = false;
    }
  }
</script>

<section class="section">
  <div class="container">
    <h1 class="title is-4">{$t('settings.title')}</h1>

    <div class="columns is-multiline">
      <div class="column is-6">
        <div class="box">
          <h2 class="title is-6">{$t('settings.appearance.title')}</h2>
          <div class="field">
            <label class="label">{$t('settings.appearance.theme_label')}</label>
            <div class="control">
              <div class="select is-fullwidth">
                <select on:change={onThemeChange} bind:value={$app.theme}>
                  {#each themes as tItem}
                    <option value={tItem.id}>{$t(`settings.appearance.theme.${tItem.id}`)}</option>
                  {/each}
                </select>
              </div>
            </div>
            <p class="help">{$t(`settings.appearance.hint.${$app.theme}`)}</p>
          </div>
        </div>
      </div>

      <div class="column is-6">
        <div class="box">
          <h2 class="title is-6">{$t('settings.language.title')}</h2>
          <div class="field">
            <label class="label">{$t('settings.language.label')}</label>
            <div class="control">
              <div class="select is-fullwidth">
                <select on:change={onLocaleChange} bind:value={$locale}>
                  {#each locales as l}
                    <option value={l.id}>{l.label}</option>
                  {/each}
                </select>
              </div>
            </div>
            <p class="help">{$t('settings.language.help')}</p>
          </div>
        </div>
      </div>

      <div class="column is-6">
        <div class="box">
          <h2 class="title is-6">{$t('settings.layout.title')}</h2>
          <div class="field">
            <label class="checkbox">
              <input
                type="checkbox"
                checked={$app.sidebarOpen}
                on:change={onSidebarToggle}
              />
              {$t('settings.layout.keep_sidebar_open')}
            </label>
          </div>
        </div>
      </div>

      <div class="column is-6">
        <div class="box">
          <h2 class="title is-6">{$t('settings.diagnostics.title')}</h2>
          <div class="field is-flex is-align-items-center is-justify-content-space-between" style="gap: .75rem;">
            <div>
              <p class="is-size-7 has-text-grey">{$t('settings.diagnostics.app_version')}</p>
              <p class="has-text-weight-semibold">{$app.appVersion}</p>
            </div>
            <div>
              <p class="is-size-7 has-text-grey">{$t('settings.diagnostics.status')}</p>
              <p class={"has-text-weight-semibold " + ($app.online ? 'has-text-success' : 'has-text-danger')}>
                {$app.online ? $t('settings.diagnostics.online') : $t('settings.diagnostics.offline')}
              </p>
            </div>
          </div>

          <div class="field mt-4">
            <label class="label">{$t('settings.logs.title')}</label>
            <div class="buttons">
              <button class="button is-danger is-light" type="button" on:click={clearLogs} disabled={!isTauri() || clearBusy}>
                <span class="icon"><Icon name="Trash2" size={16} /></span>
                <span>{clearBusy ? $t('settings.logs.clearing') : $t('settings.logs.clear_all')}</span>
              </button>
            </div>
            {#if !isTauri()}
              <p class="help">{$t('settings.logs.tauri_only')}</p>
            {/if}
            {#if clearError}
              <p class="help has-text-danger">{clearError}</p>
            {/if}
          </div>
        </div>
      </div>
    </div>
  </div>
</section>
