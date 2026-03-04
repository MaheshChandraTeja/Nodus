import type { UnlistenFn } from '@tauri-apps/api/event';
import type { Policy } from '@/lib/types/policy';
import { invoke } from '@tauri-apps/api/core';

type AnyRecord = Record<string, any>;


let _isTauri =
  typeof window !== 'undefined' &&
  ('__TAURI_INTERNALS__' in (window as any) || '__TAURI__' in (window as any));

let _invoke: (<T>(cmd: string, args?: AnyRecord) => Promise<T>) | null = null;
let _listen: (<T>(event: string, handler: (e: { event: string; payload: T }) => void) => Promise<UnlistenFn>) | null = null;

async function ensureCore() {
  if (!_isTauri) throw new Error('Tauri runtime not detected. Launch via Tauri.');
  if (_invoke && _listen) return;
  const [{ invoke }, { listen }] = await Promise.all([
    import('@tauri-apps/api/core'),
    import('@tauri-apps/api/event'),
  ]);
  _invoke = invoke as any;
  _listen = listen as any;
}

export function isTauri() { return _isTauri; }
export async function ready() { if (_isTauri) await ensureCore(); }


function getInvoke<T>(): (cmd: string, args?: AnyRecord) => Promise<T> {
  return async (cmd: string, args?: AnyRecord) => {
    await ensureCore();
    return (_invoke as any)(cmd, args);
  };
}
function getListen<T>(): (event: string, handler: (e: { event: string; payload: T }) => void) => Promise<UnlistenFn> {
  return async (event: string, handler: (e: { event: string; payload: T }) => void) => {
    await ensureCore();
    return (_listen as any)(event, handler);
  };
}

async function withTimeout<T>(p: Promise<T>, ms = 120_000): Promise<T> {
  return new Promise<T>((resolve, reject) => {
    const t = setTimeout(() => reject(new Error(`Operation timed out after ${ms}ms`)), ms);
    p.then(v => { clearTimeout(t); resolve(v); }, e => { clearTimeout(t); reject(e); });
  });
}


export type RunId = string;
export interface EngineScanParams { job_id: string; }
export interface EnginePlanParams { job_id: string; }
export interface EngineRunParams  { job_id: string; plan_id?: string; dry_run?: boolean; }
export interface EngineCancelParams { run_id: RunId; }
export interface ReceiptIdParams { id: string; }
export interface CapsulePackFromReceiptParams { receipt_id: string; out_path: string; }
export interface CapsuleApplyParams { ndc_path: string; dest_endpoint_id: string; }

export interface JobProgressEvent {
  runId: RunId;
  stage: 'scan'|'diff'|'plan'|'transfer'|'verify'|'commit'|'finish'|'error';
  filesDone?: number; filesTotal?: number;
  completedBytes?: number; totalBytes?: number;
  throughputBps?: number; detail?: string; ts?: string;
}
export interface JobLogEvent { runId: RunId; level: 'TRACE'|'DEBUG'|'INFO'|'WARN'|'ERROR'; message: string; ts: string; }
export interface JobStateEvent { runId: RunId; state: 'queued'|'running'|'paused'|'completed'|'failed'|'cancelled'; rc?: number; ts: string; }
export interface CapsuleEvent { runId: RunId; capsulePath: string; receiptHash: string; bytes: number; ts: string; }

export const Engine = {
  scan:  async (params: EngineScanParams) => withTimeout(getInvoke<any>()('engine_scan', { params })),
  plan:  async (params: EnginePlanParams) => withTimeout(getInvoke<any>()('engine_plan', { params })),
  run:   async (params: EngineRunParams)  => withTimeout(getInvoke<RunId>()('engine_run', { params }), 24*60*60*1000),
  cancel:async (params: EngineCancelParams)=> withTimeout(getInvoke<void>()('engine_cancel', { params })),
  emitCapsule:   async (run_id: RunId, out_dir?: string) =>
    withTimeout(getInvoke<{ capsulePath: string; receiptHash: string; bytes: number }>()('engine_capsule_emit', { runId: run_id, outDir: out_dir })),
  verifyCapsule: async (capsule_path: string, dest_endpoint_id: string) =>
    withTimeout(getInvoke<{ ok: boolean; receiptHash: string; details?: any }>()('engine_capsule_verify', { capsulePath: capsule_path, destEndpointId: dest_endpoint_id })),
  receipt_get: async (params: ReceiptIdParams) =>
    withTimeout(getInvoke<any>()('receipt_get', { id: params.id })),
  receipt_manifest_read: async (params: ReceiptIdParams) =>
    withTimeout(getInvoke<any>()('receipt_manifest_read', { id: params.id })),
  receipt_verify: async (params: ReceiptIdParams) =>
    withTimeout(getInvoke<boolean>()('receipt_verify', { id: params.id })),
  capsule_pack_from_receipt: async (params: CapsulePackFromReceiptParams) =>
    withTimeout(getInvoke<any>()('capsule_pack_from_receipt', { receiptId: params.receipt_id, outPath: params.out_path })),
  capsule_apply: async (params: CapsuleApplyParams) =>
    withTimeout(getInvoke<void>()('capsule_apply', { ndcPath: params.ndc_path, destEndpointId: params.dest_endpoint_id })),
};

export const Secrets = {
  get: (key: string)                => withTimeout(getInvoke<string|null>()('secrets_get', { key })),
  set: (key: string, value: string)  => withTimeout(getInvoke<void>()('secrets_set', { key, value })),
  delete: (key: string)              => withTimeout(getInvoke<void>()('secrets_delete', { key })),
};


export const Events = {
  onJobProgress:   (handler: (e: JobProgressEvent) => void) => getListen<JobProgressEvent>()('nodus://job-progress', (ev) => handler(ev.payload)),
  onJobLog:        (handler: (e: JobLogEvent) => void)      => getListen<JobLogEvent>()('nodus://job-log', (ev) => handler(ev.payload)),
  onJobState:      (handler: (e: JobStateEvent) => void)    => getListen<JobStateEvent>()('nodus://job-state', (ev) => handler(ev.payload)),
  
  onCapsuleEmitted:(handler: (e: CapsuleEvent) => void)     => getListen<CapsuleEvent>()('nodus://capsule', (ev) => handler(ev.payload)),
};

export const DB = {
  async query<T = any>(
    sql: string,
    vars?: Record<string, unknown> | any[]
  ): Promise<[T[]]> {
    const m = sql.match(/^CREATE\s+(\w+)\s+CONTENT\s+\$data\s+RETURN\s+\*\s*$/i);
    if (m) {
      const table = m[1];
      const src = (vars as Record<string, any>)?.data ?? {};

      const now = new Date().toISOString();
      const data: Record<string, any> = {
        id: src.id ?? (globalThis.crypto?.randomUUID?.() ?? String(Date.now())),
        created_at: src.created_at ?? now,
        updated_at: src.updated_at ?? now,
        ...src,
      };

      const cols = Object.keys(data);
      const placeholders = cols.map(() => '?').join(',');
      const args = cols.map((k) => {
        const v = data[k];
        return v !== null && typeof v === 'object' ? JSON.stringify(v) : v;
      });

      await getInvoke<any>()('db_query', {
        sql: `INSERT INTO ${table} (${cols.join(',')}) VALUES (${placeholders})`,
        vars: args,
      });

      const rows = await getInvoke<T[]>()('db_query', {
        sql: `SELECT * FROM ${table} WHERE id = ?`,
        vars: [data.id],
      });
      return [rows];
    }

    if (Array.isArray(vars)) {
      const rows = await getInvoke<T[]>()('db_query', { sql, vars });
      return [rows];
    }

    if (vars && typeof vars === 'object') {
      const args: any[] = [];
      const out = sql.replace(/\$([a-zA-Z_]\w*)/g, (_m, k) => {
        args.push((vars as any)[k]);
        return '?';
      });
      const rows = await getInvoke<T[]>()('db_query', { sql: out, vars: args });
      return [rows];
    }

    const rows = await getInvoke<T[]>()('db_query', { sql, vars: [] });
    return [rows];
  },
};


export const Commands = {
  jobsRun:  (payload: { job_id: string; plan_id?: string; dry_run?: boolean }) => Engine.run(payload),
  jobsScan: (payload: { job_id: string }) => Engine.scan(payload),
  jobsPlan: (payload: { job_id: string }) => Engine.plan(payload),
  receiptsVerify: (payload: { capsule_path: string; dest_endpoint_id: string }) => Engine.verifyCapsule(payload.capsule_path, payload.dest_endpoint_id),
  capsulesApply:  (payload: { run_id: string; out_dir?: string }) => Engine.emitCapsule(payload.run_id, payload.out_dir),
  loggingSetLevel:(level: 'trace'|'debug'|'info'|'warn'|'error') => Logging.setLevel(level),
  dbQuery:  <T=unknown>(sql: string, vars?: Record<string, unknown>|any[]) => DB.query<T>(sql, vars),
};


export async function dbQuery<T = any>(sql: string, vars: any[] = []): Promise<T> {
  return getInvoke<T>()('db_query', { sql, vars });
}
export type EndpointRow = { id: string; name: string; kind: string };
export async function listEndpoints(): Promise<EndpointRow[]> {
  return dbQuery<EndpointRow[]>('SELECT id, name, kind FROM endpoints ORDER BY name', []);
}
export type NewJob = {
  id: string; name: string; description?: string;
  mode: 'live'|'one_time'; srcEndpointId: string; destEndpointId: string;
};
export async function createJob(j: NewJob) {
  return dbQuery<{ rowsAffected: number }>(
    `INSERT INTO jobs (id, name, description, mode, src_endpoint_id, dest_endpoint_id, created_at, updated_at)
     VALUES (?, ?, ?, ?, ?, ?, datetime('now'), datetime('now'))`,
    [j.id, j.name, j.description ?? '', j.mode, j.srcEndpointId, j.destEndpointId]
  );
}
export async function runJob(jobId: string, opts?: { planId?: string; dryRun?: boolean }) {
  return Engine.run({ job_id: jobId, plan_id: opts?.planId, dry_run: opts?.dryRun ?? false });
}
export async function pickFolder(): Promise<string | null> {
  const { open } = await import('@tauri-apps/plugin-dialog');
  const out = await open({ directory: true, multiple: false });
  return typeof out === 'string' ? out : null;
}

export async function sqlRows<T = any>(sql: string, vars?: Record<string, unknown> | any[]): Promise<T[]> {
  const [rows] = await DB.query<T>(sql, vars);
  return rows ?? [];
}

export function parseConfig(cfg: any): any {
  if (cfg && typeof cfg === 'string') {
    try { return JSON.parse(cfg); } catch {}
  }
  return cfg ?? {};
}

export function prettyPath(p: string): string {
  if (!p) return '';
  let s = p.replace(/\\\\/g, '\\').replace(/\\+/g, '\\').replace(/\/+/g, '/');
  if (s.length > 60) {
    const parts = s.split(/[\\/]/);
    if (parts.length > 3) s = parts[0] + '/' + parts[1] + '/…/' + parts[parts.length - 1];
  }
  return s;
}

export async function updateEndpoint(id: string, patch: Record<string, any>) {
  const cols = Object.keys(patch);
  const sets = cols.map(c => `${c} = ?`).join(', ');
  const args = cols.map(c => (c === 'config' ? JSON.stringify(patch[c]) : patch[c]));
  args.push(id);
  return dbQuery<{ rowsAffected: number }>(
    `UPDATE endpoints SET ${sets}, updated_at = datetime('now') WHERE id = ?`,
    args
  );
}

export async function deleteEndpoint(id: string) {
  return dbQuery<{ rowsAffected: number }>(`DELETE FROM endpoints WHERE id = ?`, [id]);
}

function looksLikeJson(s: string) {
  const t = s?.trim?.() ?? '';
  return (t.startsWith('{') && t.endsWith('}')) || (t.startsWith('[') && t.endsWith(']'));
}

function parseMaybeJson<T = any>(v: any): T | any {
  if (typeof v !== 'string') return v;
  if (!looksLikeJson(v)) return v;
  try { return JSON.parse(v); } catch { return v; }
}

export async function getPolicyById(id: string) {
  const [rows] = await DB.query<any>('SELECT *, id FROM policies WHERE id = ?', [id]);
  const p = rows?.[0] ?? null;
  if (p && typeof p.filters === 'string') {
    try { p.filters = JSON.parse(p.filters); } catch {}
  }
  return p;
}

export async function resolvePolicyRef(ref: any) {
  if (!ref) return null;
  if (typeof ref === 'object') {
    if (typeof ref.filters === 'string') {
      try { ref.filters = JSON.parse(ref.filters); } catch {}
    }
    return ref;
  }
  if (typeof ref === 'string') {
    if (looksLikeJson(ref)) {
      const obj = parseMaybeJson<any>(ref);
      if (obj && typeof obj === 'object' && typeof obj.filters === 'string') {
        try { obj.filters = JSON.parse(obj.filters); } catch {}
      }
      return obj;
    }
    return getPolicyById(ref);
  }
  return null;
}

export type Endpoint = { id: string; name: string; kind: string; config?: any };

export async function getEndpointMap(): Promise<Record<string, Endpoint>> {
  const [rows] = await DB.query<any>('SELECT id, name, kind, config FROM endpoints', []);
  const map: Record<string, Endpoint> = {};
  for (const r of rows ?? []) {
    const cfg = typeof r.config === 'string' ? (() => { try { return JSON.parse(r.config); } catch { return r.config; }})() : r.config;
    map[r.id] = { id: r.id, name: r.name, kind: r.kind, config: cfg };
  }
  return map;
}

export async function listJobsExpanded() {
  const [rows] = await DB.query<any>('SELECT * FROM jobs ORDER BY updated_at DESC', []);
  const epMap = await getEndpointMap();
  const out: any[] = [];
  for (const j of rows ?? []) {
    const srcId = j.source ?? j.src_endpoint_id;
    const dstId = j.destination ?? j.dest_endpoint_id;
    const policyRef = j.policy ?? j.policy_id;
    const policy = await resolvePolicyRef(policyRef);
    out.push({
      ...j,
      source_ep: srcId ? epMap[srcId] : null,
      dest_ep:   dstId ? epMap[dstId] : null,
      policy,
    });
  }
  return out;
}

const MODE_OPTIONS = ['mirror', 'one_way', 'bidirectional'] as const;
const CHECKSUM_OPTIONS = ['blake3'] as const;

const MODE_SET = new Set<Policy['mode']>(MODE_OPTIONS);
const CHECKSUM_SET = new Set<Policy['checksum']>(CHECKSUM_OPTIONS);

export function normalizePolicy(raw: any): Policy {
  const mode: Policy['mode'] = MODE_SET.has(raw?.mode) ? raw.mode : 'mirror';
  const checksum: Policy['checksum'] =
    CHECKSUM_SET.has(raw?.checksum) ? raw.checksum : CHECKSUM_OPTIONS[0];

  let filters = raw?.filters;
  if (typeof filters === 'string') {
    try { filters = JSON.parse(filters); } catch {}
  }
  if (!filters || !Array.isArray(filters.include) || !Array.isArray(filters.exclude)) {
    filters = { include: ['**/*'], exclude: [] };
  }

  return {
    mode,
    no_delete_on_source_delete: !!raw?.no_delete_on_source_delete,
    trash_on_delete: !!raw?.trash_on_delete,
    checksum,
    filters,
  };
}


export const Logging = {
  list: (opts: { level?: 'info'|'warn'|'error'|'debug'|'trace'; q?: string; limit?: number } = {}) =>
    invoke<any[]>('logs_list', {
      level: opts.level,
      q: opts.q,
      limit: opts.limit ?? 500
    }),
  setLevel: (level: 'trace'|'debug'|'info'|'warn'|'error') =>
    invoke<void>('logging_set_level', { level }),
  emit: async (level: 'trace'|'debug'|'info'|'warn'|'error', message: string, fields?: Record<string, any>) => {
    if (!_isTauri) return;
    try {
      await getInvoke<void>()('logs_emit', { level, message, fields });
    } catch {
      
    }
  },
  clear: async () => {
    if (!_isTauri) return;
    await getInvoke<void>()('logs_clear', {});
  },
};
