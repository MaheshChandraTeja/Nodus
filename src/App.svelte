<script lang="ts">
  import { Router, Route, Link } from 'svelte-routing';
  import Topbar from '@/lib/components/layout/Topbar.svelte';
  import Sidebar from '@/lib/components/layout/Sidebar.svelte';
  import Footer from '@/lib/components/layout/Footer.svelte';
  import { routes, titleForPath } from '@/lib/router';
  import { runtime } from '@/lib/runtime';
  import { t } from 'svelte-i18n';

  import EndpointList from '@/lib/components/endpoints/EndpointList.svelte';
  import JobList from '@/lib/components/jobs/JobList.svelte';

  import LogViewer from '@/lib/components/logs/LogViewer.svelte';
  import JobsRoute from '@/routes/jobs.svelte';
  import JobsNewRoute from '@/routes/jobs/new.svelte';

  import Index from '@/routes/index.svelte';
  import PoliciesIndex from '@/routes/policies/index.svelte';
  import ScanIndex from '@/routes/scan.svelte';
  import RunsIndex from '@/routes/runs.svelte';
  import CapsulesIndex from '@/routes/capsules.svelte';
  import JobsId from '@/routes/jobs/[id].svelte';
  import SettingsIndex from '@/routes/settings.svelte';

  import ReceiptsIndex from '@/routes/receipts/index.svelte';
  import ReceiptsId    from '@/routes/receipts/[id].svelte';

  import TitleUpdater from '@/lib/components/layout/TitleUpdater.svelte';
  import '@/styles/app.scss';

  let isTauri = false;
  let sidebarOpen = true;

  function handleToggleSidebar() {
    sidebarOpen = !sidebarOpen;
  }

  (async () => {
    const r = await runtime;
    isTauri = r.isTauri;
  })();

</script>

{#if !isTauri}
  <div class="notification is-danger is-light">
    {$t('app.tauri_required')}
  </div>
{/if}

<div class="nodus-app">
  <Topbar on:toggle-sidebar={handleToggleSidebar} />

  <Router>
    <div class="app-body">
      <div class="title-updater">
        <TitleUpdater />
      </div>

      <div class="app-sidebar">
        <Sidebar {routes} {sidebarOpen} />
      </div>
      <main class="app-main">
        <Route path="/"><Index /></Route>
        <Route path="/endpoints"><section class="section"><div class="container"><EndpointList /></div></section></Route>
        <Route path="/jobs"><section class="section"><div class="container"><JobList /></div></section></Route>
        <Route path="/logs"><section class="section"><div class="container"><LogViewer /></div></section></Route>
        <Route path="/jobs/new"><JobsNewRoute /></Route>
        <Route path="/jobs/:id" let:params><JobsId id={params.id} /></Route>
        <Route path="/policies" component={PoliciesIndex} />
        <Route path="/scan" component={ScanIndex} />
        <Route path="/receipts" component={ReceiptsIndex} />
        <Route path="/receipts/:id" let:params><ReceiptsId id={params.id} /></Route>

        <Route path="/runs" component={RunsIndex} />
        <Route path="/capsules" component={CapsulesIndex} />
        <Route path="/settings" component={SettingsIndex} />

        <Route path="*"><section class="section"><div class="container"><h1 class="title is-4">{$t('app.not_found_title')}</h1><p class="content">{$t('app.not_found_body')}</p><Link to="/" class="button is-primary">{$t('app.back_to_dashboard')}</Link></div></section></Route>
      </main>
    </div>
  </Router>
  <Footer />
</div>

<style>
  .nodus-app {
    min-height: 100vh;
    display: grid;
    grid-template-rows: auto 1fr auto;
  }
  .app-body {
    display: grid;
    grid-template-columns: 260px 1fr;
    grid-template-areas: "sidebar main";
    align-items: stretch;
  }
  .app-sidebar {
    grid-area: sidebar;
    min-width: 0;
  }
  .app-main {
    grid-area: main;
    min-width: 0;
    background: var(--bg, #0f1116);
  }
  .title-updater {
    display: contents;
  }

  :global(html.theme-dark) {
    --bg: #0f1116;
  }
  :global(html:not(.theme-dark)) {
    --bg: #fbfbfb;
  }

  @media (max-width: 1024px) {
  .app-body {
    grid-template-columns: 0 1fr;
    grid-template-areas: "sidebar main";
  }
  }
</style>
