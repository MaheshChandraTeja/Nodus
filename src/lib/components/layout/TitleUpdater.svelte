<script lang="ts">
  import { onDestroy } from 'svelte';
  import { useLocation } from 'svelte-routing';
  import { _ as t, locale } from 'svelte-i18n';
  import { titleForPath } from '@/lib/router';

  const location = useLocation();

  $: titleKey = titleForPath($location?.pathname ?? '/') ?? 'nav.dashboard';
  $: document.title = `${$t(titleKey)} · Nodus`;

  const unsubscribe = locale.subscribe(() => {
    document.title = `${$t(titleKey)} · Nodus`;
  });

  onDestroy(unsubscribe);
</script>
