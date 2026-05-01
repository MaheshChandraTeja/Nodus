<script lang="ts">
  import Icon from '@/lib/components/common/Icon.svelte';
  import { Engine } from '@/lib/api/tauri';
  import { t } from 'svelte-i18n';
  export let id: string;

  let receipt: any = null;
  let manifest: any = null;
  let loading = true;
  let verifying = false;
  let packedPath: string | null = null;
  let err: string | null = null;

  async function load() {
    loading = true; err = null;
    try {
      receipt = await Engine.receipt_get({ id });
      manifest = await Engine.receipt_manifest_read({ id });
    } catch (e:any) { err = e?.message ?? String(e); }
    finally { loading = false; }
  }
  $: load();

  async function verify() {
    verifying = true;
    try {
      const ok = await Engine.receipt_verify({ id });
      receipt.verified = ok;
    } catch(e:any) { err = e?.message ?? String(e); }
    finally { verifying = false; }
  }

  async function packCapsule() {
    err = null; packedPath = null;
    try {
      
      const suggested = (receipt?.path ?? '').replace(/manifest\.json$/, 'capsule.ndc');
      const header = await Engine.capsule_pack_from_receipt({ receipt_id: id, out_path: suggested });
      packedPath = suggested;
    } catch (e:any) { err = e?.message ?? String(e); }
  }
</script>

{#if loading}
  <progress class="progress is-small is-info" max="100">loading</progress>
{:else if err}
  <div class="notification is-danger is-light">{err}</div>
{:else}
  <div class="box receipt-detail">
    <h3 class="title is-5">{$t('receipts.detail.title')}</h3>
    <p class="is-size-7"><strong>{$t('receipts.detail.id')}:</strong> <code>{receipt?.id}</code></p>
    <p class="is-size-7"><strong>{$t('receipts.detail.merkle_root')}:</strong> <code>{receipt?.merkle_root}</code></p>
    <p class="is-size-7"><strong>{$t('receipts.detail.manifest')}:</strong> <code>{receipt?.manifest_hash}</code></p>
    <p class="is-size-7"><strong>{$t('receipts.detail.manifest_path')}:</strong> <code>{receipt?.path}</code></p>
    <div class="buttons mt-3">
      <button class="button is-info is-light" on:click={verify} disabled={verifying}>
        <span class="icon"><Icon name="ShieldCheck" size={16} /></span>
        <span>{receipt?.verified ? $t('receipts.detail.reverify') : $t('receipts.detail.verify')}</span>
      </button>
      <button class="button is-primary" on:click={packCapsule}>
        <span class="icon"><Icon name="Package" size={16} /></span>
        <span>{$t('receipts.detail.pack_capsule')}</span>
      </button>
      {#if packedPath}
        <span class="tag is-success is-light">{$t('receipts.detail.saved')}: <code>{packedPath}</code></span>
      {/if}
    </div>
  </div>

  <div class="box receipt-detail">
    <h3 class="title is-6">{$t('receipts.detail.manifest_files')} ({manifest?.files?.length ?? 0})</h3>
    <div class="table-container">
      <table class="table is-fullwidth is-hoverable is-size-7">
        <thead>
          <tr>
            <th>{$t('receipts.detail.name')}</th>
            <th>{$t('receipts.detail.path')}</th>
            <th>{$t('receipts.detail.mime')}</th>
            <th>{$t('receipts.detail.modified')}</th>
            <th>{$t('receipts.detail.size')}</th>
            <th>{$t('receipts.detail.chunks')}</th>
          </tr>
        </thead>
        <tbody>
          {#each manifest?.files ?? [] as f (f.rel)}
            <tr>
              <td>{f.name ?? f.rel?.split('/').pop() ?? f.rel}</td>
              <td><code>{f.rel}</code></td>
              <td>{f.mime ?? '-'}</td>
              <td>{f.modified_at ? new Date(f.modified_at).toLocaleString() : '-'}</td>
              <td>{((f.size ?? 0) / 1_048_576).toFixed(2)} MB</td>
              <td>{f.chunks?.length ?? 0}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </div>
{/if}
