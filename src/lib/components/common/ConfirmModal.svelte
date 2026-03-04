<script lang="ts">
  import { createEventDispatcher, onMount } from 'svelte';
  import { t } from 'svelte-i18n';

  export let open = false;
  export let title: string | undefined;
  export let message: string | undefined;
  export let confirmText: string | undefined;
  export let cancelText: string | undefined;
  export let kind: 'default' | 'danger' | 'warning' | 'success' = 'default';
  export let busy = false;
  export let preventCloseOnBgClick = false;

  const dispatch = createEventDispatcher();
  let confirmBtn: HTMLButtonElement | null = null;
  let modalEl: HTMLElement | null = null;

  $: if (!title) title = $t('modal.confirm_title');
  $: if (!message) message = $t('modal.confirm_message');
  $: if (!confirmText) confirmText = $t('actions.confirm');
  $: if (!cancelText) cancelText = $t('actions.cancel');

  function close() {
    if (busy) return;
    open = false;
    dispatch('cancel');
  }
  function confirm() {
    if (busy) return;
    dispatch('confirm');
  }

  function onBgClick(e: MouseEvent) {
    if (preventCloseOnBgClick) return;
    if ((e.target as HTMLElement)?.classList.contains('modal-background')) close();
  }

  function handleKey(e: KeyboardEvent) {
    if (!open) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      close();
    } else if (e.key === 'Enter') {
      e.preventDefault();
      confirm();
    } else if (e.key === 'Tab') {
      const focusables = modalEl?.querySelectorAll<HTMLElement>(
        'button, [href], input, select, textarea, [tabindex]:not([tabindex="-1"])'
      );
      if (!focusables || focusables.length === 0) return;
      const first = focusables[0];
      const last = focusables[focusables.length - 1];
      if (e.shiftKey && document.activeElement === first) {
        e.preventDefault(); last.focus();
      } else if (!e.shiftKey && document.activeElement === last) {
        e.preventDefault(); first.focus();
      }
    }
  }

  onMount(() => {
    const key = (e: KeyboardEvent) => handleKey(e);
    window.addEventListener('keydown', key);
    return () => window.removeEventListener('keydown', key);
  });

  $: if (open) {
    queueMicrotask(() => confirmBtn?.focus());
  }
</script>

<div class="modal" class:is-active={open} on:click={onBgClick} aria-hidden={!open} role="dialog" aria-modal="true">
  <div class="modal-background"></div>

  <div class="modal-card" bind:this={modalEl} style="max-width: 520px;">
    <header class="modal-card-head">
      <p class="modal-card-title">{title}</p>
      <button class="delete" aria-label={$t('actions.close')} on:click={close} disabled={busy}></button>
    </header>

    <section class="modal-card-body">
      <slot>
        <p class="content">{message}</p>
      </slot>
    </section>

    <footer class="modal-card-foot is-justify-content-flex-end">
      <button class="button" on:click={close} disabled={busy}>{cancelText}</button>
      <button
        class="button"
        class:is-danger={kind === 'danger'}
        class:is-warning={kind === 'warning'}
        class:is-success={kind === 'success'}
        class:is-primary={kind === 'default'}
        on:click={confirm}
        bind:this={confirmBtn}
        disabled={busy}
      >
        {#if busy}
          <span class="loader"></span>
        {/if}
        {confirmText}
      </button>
    </footer>
  </div>
</div>

<style>
  .loader {
    width: 14px; height: 14px; border-radius: 50%;
    border: 2px solid rgba(255,255,255,0.3);
    border-top-color: rgba(255,255,255,0.95);
    display: inline-block; margin-right: 8px; animation: spin .8s linear infinite;
  }
  @keyframes spin { to { transform: rotate(360deg); } }
</style>
