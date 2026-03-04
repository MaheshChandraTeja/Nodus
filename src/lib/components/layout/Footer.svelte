<script lang="ts">
  import { _ as t } from 'svelte-i18n';
</script>

<footer class="footer has-text-centered">
  <p class="has-text-grey">
    {$t('footer.tagline')}
  </p>
  <p class="is-size-7 has-text-grey-light">
    {$t('footer.copyright')}
  </p>
</footer>

<style>
  footer {
    padding: 1rem;
  }
</style>
