<script lang="ts">
  import type { EndpointInput, EndpointKind } from '@/lib/types/endpoints';
  import { createEventDispatcher, onMount } from 'svelte';
  import { DB } from '@/lib/api/tauri';
  import { t } from 'svelte-i18n';

  type EndpointKind =
    | 'local' | 'sftp' | 'scp' | 'ftp' | 'ftps' | 'webdav' | 'https'
    | 's3' | 'gcs' | 'azure_blob' | 'dropbox' | 'gdrive';

  export let initial: {
    id?: string;
    name?: string;
    kind?: EndpointKind;
    config?: Record<string, any>;
  } = {};

  export let mode: 'create' | 'edit' = initial?.id ? 'edit' : 'create';
  export let submitLabel: string | undefined;

  $: if (!submitLabel) submitLabel = mode === 'edit' ? $t('endpoints.save_changes') : $t('endpoints.create_endpoint');

  const dispatch = createEventDispatcher();

  let name = initial.name ?? '';
  let kind: EndpointKind = (initial.kind as EndpointKind) ?? 'local';
  let config: Record<string, any> = structuredClone(initial.config ?? {});
  let busy = false;
  let error: string | null = null;

  type Field = { key: string; labelKey: string; type?: 'text'|'password'|'number'|'checkbox'; required?: boolean; helpKey?: string };
  const schema: Record<EndpointKind, Array<Field>> = {
    local: [{ key: 'path', labelKey: 'endpoints.fields.root_path', required: true, helpKey: 'endpoints.help.absolute_path' }],
    sftp: [
      { key: 'host', labelKey: 'endpoints.fields.host', required: true },
      { key: 'port', labelKey: 'endpoints.fields.port', type: 'number' },
      { key: 'username', labelKey: 'endpoints.fields.username' },
      { key: 'password_ref', labelKey: 'endpoints.fields.password_secret_key', type: 'password' },
      { key: 'private_key_ref', labelKey: 'endpoints.fields.private_key_secret_key' },
      { key: 'root', labelKey: 'endpoints.fields.remote_root_optional' }
    ],
    scp: [
      { key: 'host', labelKey: 'endpoints.fields.host', required: true },
      { key: 'port', labelKey: 'endpoints.fields.port', type: 'number' },
      { key: 'username', labelKey: 'endpoints.fields.username' },
      { key: 'private_key_ref', labelKey: 'endpoints.fields.private_key_secret_key' },
      { key: 'root', labelKey: 'endpoints.fields.remote_root_optional' }
    ],
    ftp: [
      { key: 'host', labelKey: 'endpoints.fields.host', required: true },
      { key: 'port', labelKey: 'endpoints.fields.port', type: 'number' },
      { key: 'username', labelKey: 'endpoints.fields.username' },
      { key: 'password_ref', labelKey: 'endpoints.fields.password_secret_key', type: 'password' },
      { key: 'root', labelKey: 'endpoints.fields.remote_root_optional' }
    ],
    ftps: [
      { key: 'host', labelKey: 'endpoints.fields.host', required: true },
      { key: 'port', labelKey: 'endpoints.fields.port', type: 'number' },
      { key: 'username', labelKey: 'endpoints.fields.username' },
      { key: 'password_ref', labelKey: 'endpoints.fields.password_secret_key', type: 'password' },
      { key: 'root', labelKey: 'endpoints.fields.remote_root_optional' }
    ],
    webdav: [
      { key: 'url', labelKey: 'endpoints.fields.base_url', required: true },
      { key: 'username', labelKey: 'endpoints.fields.username' },
      { key: 'password_ref', labelKey: 'endpoints.fields.password_secret_key', type: 'password' }
    ],
    https: [
      { key: 'url', labelKey: 'endpoints.fields.base_url', required: true },
      { key: 'auth_header_ref', labelKey: 'endpoints.fields.auth_header_secret_key' }
    ],
    s3: [
      { key: 'bucket', labelKey: 'endpoints.fields.bucket', required: true },
      { key: 'region', labelKey: 'endpoints.fields.region', required: true, helpKey: 'endpoints.help.region_example' },
      { key: 'access_key_ref', labelKey: 'endpoints.fields.access_key_secret_key', required: true },
      { key: 'secret_key_ref', labelKey: 'endpoints.fields.secret_key_secret_key', required: true },
      { key: 'endpoint_url', labelKey: 'endpoints.fields.endpoint_url' },
      { key: 'path_style', labelKey: 'endpoints.fields.path_style', type: 'checkbox' },
      { key: 'prefix', labelKey: 'endpoints.fields.key_prefix_optional' }
    ],
    gcs: [
      { key: 'bucket', labelKey: 'endpoints.fields.bucket', required: true },
      { key: 'sa_json_ref', labelKey: 'endpoints.fields.service_account_json_secret_key', required: true },
      { key: 'prefix', labelKey: 'endpoints.fields.key_prefix_optional' }
    ],
    azure_blob: [
      { key: 'container', labelKey: 'endpoints.fields.container', required: true },
      { key: 'account', labelKey: 'endpoints.fields.account_name', required: true },
      { key: 'sas_token_ref', labelKey: 'endpoints.fields.sas_token_secret_key', required: true },
      { key: 'prefix', labelKey: 'endpoints.fields.blob_prefix_optional' }
    ],
    dropbox: [
      { key: 'access_token_ref', labelKey: 'endpoints.fields.access_token_secret_key', required: true },
      { key: 'root', labelKey: 'endpoints.fields.root_optional', helpKey: 'endpoints.help.root_example' }
    ],
    gdrive: [
      { key: 'token_ref', labelKey: 'endpoints.fields.oauth_token_secret_key', required: true },
      { key: 'folder_id', labelKey: 'endpoints.fields.default_folder_id_optional', helpKey: 'endpoints.help.folder_id_hint' }
    ]
  };

  function defaultFor(f: Field) {
    if (f.type === 'checkbox') return false;
    return '';
  }

  onMount(() => {
    
    for (const f of schema[kind]) {
      if (!(f.key in config)) config[f.key] = defaultFor(f);
    }
  });

  
  $: if (kind && schema[kind]) {
    const next: Record<string, any> = {};
    for (const f of schema[kind]) next[f.key] = (config[f.key] ?? defaultFor(f));
    config = next;
  }

  function coerceConfig(kind: EndpointKind, cfg: Record<string, any>) {
    const out: Record<string, any> = {};
    for (const f of schema[kind]) {
      const v = cfg[f.key];
      if (f.type === 'number') {
        out[f.key] = (v === '' || v === null || v === undefined) ? null : Number(v);
      } else if (f.type === 'checkbox') {
        out[f.key] = !!v;
      } else {
        out[f.key] = typeof v === 'string' ? v.trim() : v;
      }
    }
    return out;
  }

  async function save() {
    error = null;
    if (!name.trim()) { error = $t('endpoints.name_required'); return; }
    busy = true;
    try {
      const cleanConfig = coerceConfig(kind, config);

      if (mode === 'create') {
        const res = await DB.query<any>(
          'CREATE endpoints CONTENT $data RETURN *',
          { data: { name, kind, config: cleanConfig } }
        );
        const row = Array.isArray(res) ? (res[0]?.[0] ?? null) : res;
        dispatch('saved', { endpoint: row ?? { name, kind, config: cleanConfig } });
      } else {
        const res = await DB.query<any>(
          'UPDATE $id SET name = $name, kind = $kind, config = $config, updated_at = time::now() RETURN *',
          { id: initial.id, name, kind, config: cleanConfig }
        );
        const row = Array.isArray(res) ? (res[0]?.[0] ?? null) : res;
        dispatch('saved', { endpoint: row ?? { id: initial.id, name, kind, config: cleanConfig } });
      }
    } catch (e: any) {
      error = e?.message ?? String(e);
    } finally {
      busy = false;
    }
  }
</script>

<div class="box">
  
  <div class="field">
    <label class="label" for="endpoint-name">{$t('endpoints.form.name_label')}</label>
    <div class="control">
      <input
        id="endpoint-name"
        class="input"
        type="text"
        bind:value={name}
        placeholder={$t('endpoints.form.name_placeholder')}
        required
      />
    </div>
  </div>

  
  <div class="field">
    <label class="label" for="endpoint-kind">{$t('endpoints.form.type_label')}</label>
    <div class="control">
      <div class="select is-fullwidth">
        <select id="endpoint-kind" bind:value={kind}>
          <option value="local">{$t('endpoints.kind.local')}</option>
          <option value="sftp">{$t('endpoints.kind.sftp')}</option>
          <option value="scp">{$t('endpoints.kind.scp')}</option>
          <option value="ftp">{$t('endpoints.kind.ftp')}</option>
          <option value="ftps">{$t('endpoints.kind.ftps')}</option>
          <option value="webdav">{$t('endpoints.kind.webdav')}</option>
          <option value="https">{$t('endpoints.kind.https')}</option>
          <option value="s3">{$t('endpoints.kind.s3')}</option>
          <option value="gcs">{$t('endpoints.kind.gcs')}</option>
          <option value="azure_blob">{$t('endpoints.kind.azure_blob')}</option>
          <option value="dropbox">{$t('endpoints.kind.dropbox')}</option>
          <option value="gdrive">{$t('endpoints.kind.gdrive')}</option>
        </select>
      </div>
    </div>
  </div>

  
  <div class="field">
    <fieldset class="field"> <legend class="label">{$t('endpoints.form.configuration_label')}</legend>
    <div class="columns is-multiline">
      {#each schema[kind] as f (f.key)}
        <div class="column is-half">
          <label class="label is-size-7" for={`cfg-${f.key}`}>{$t(f.labelKey)}</label>
          <div class="control">
            {#if f.type === 'checkbox'}
              <label class="checkbox">
                <input id={`cfg-${f.key}`} type="checkbox" bind:checked={config[f.key]} />
                {#if f.helpKey}<span class="ml-2 is-size-7">{$t(f.helpKey)}</span>{/if}
              </label>
            {:else if f.type === 'number'}
              <input
                id={`cfg-${f.key}`}
                class="input"
                type="number"
                bind:value={config[f.key]}
                placeholder={f.helpKey ? $t(f.helpKey) : ''}
                required={!!f.required}
              />
            {:else if f.type === 'password'}
              <input
                id={`cfg-${f.key}`}
                class="input"
                type="password"
                bind:value={config[f.key]}
                placeholder={f.helpKey ? $t(f.helpKey) : ''}
                required={!!f.required}
              />
            {:else}
              <input
                id={`cfg-${f.key}`}
                class="input"
                type="text"
                bind:value={config[f.key]}
                placeholder={f.helpKey ? $t(f.helpKey) : ''}
                required={!!f.required}
              />
            {/if}
          </div>
        </div>
      {/each}
    </div>
    <p class="help is-info">
      {$t('endpoints.form.secret_hint')}
    </p>
  </div>

  {#if error}
    <div class="notification is-danger is-light">{error}</div>
  {/if}

  <div class="buttons is-right">
    <slot name="left-actions" />
    <button class="button is-primary" on:click|preventDefault={save} disabled={busy}>
      {#if busy}<span class="loader mr-2"></span>{/if}
      {submitLabel}
    </button>
  </div>
</div>

<style>
  .loader {
    width: 14px; height: 14px; border-radius: 50%;
    border: 2px solid rgba(255,255,255,0.3);
    border-top-color: rgba(255,255,255,0.95);
    display: inline-block; animation: spin .8s linear infinite;
  }
  @keyframes spin { to { transform: rotate(360deg) } }
</style>
