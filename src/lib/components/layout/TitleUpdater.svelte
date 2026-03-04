<script lang="ts">
  import { _ as t, locale } from 'svelte-i18n';
  import { onDestroy } from 'svelte';

  export let key: string;

  const unsubscribe = locale.subscribe(() => {
    document.title = `${$t(key)} · Nodus`;
  });

  onDestroy(unsubscribe);
</script>
