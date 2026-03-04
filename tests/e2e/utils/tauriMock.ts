import type { Page } from '@playwright/test';

export type TauriSeed = {
  endpoints?: Array<Record<string, any>>;
  policies?: Array<Record<string, any>>;
  jobs?: Array<Record<string, any>>;
  logs?: Array<Record<string, any>>;
  dialog?: {
    openQueue?: string[];
    defaultOpen?: string;
  };
};

export async function installTauriMock(page: Page, seed: TauriSeed = {}) {
  await page.addInitScript(
    ({ seed }) => {
      const clone = (value) => {
        if (value == null) return value;
        try {
          return JSON.parse(JSON.stringify(value));
        } catch {
          return value;
        }
      };

      const nowIso = () => new Date().toISOString();

      const looksLikeJson = (value) => {
        if (typeof value !== 'string') return false;
        const t = value.trim();
        return (t.startsWith('{') && t.endsWith('}')) || (t.startsWith('[') && t.endsWith(']'));
      };

      const maybeJson = (value) => {
        if (!looksLikeJson(value)) return value;
        try {
          return JSON.parse(value);
        } catch {
          return value;
        }
      };

      const store = {
        endpoints: clone(seed.endpoints || []),
        policies: clone(seed.policies || []),
        jobs: clone(seed.jobs || []),
        logs: clone(seed.logs || []),
        dialog: {
          openQueue: clone((seed.dialog && seed.dialog.openQueue) || []),
          defaultOpen: (seed.dialog && seed.dialog.defaultOpen) || 'C:\\Nodus\\Mock',
        },
      };

      const callbacks = new Map();
      let callbackId = 1;

      const transformCallback = (callback, once = false) => {
        const id = callbackId++;
        callbacks.set(id, (data) => {
          if (once) callbacks.delete(id);
          if (typeof callback === 'function') callback(data);
        });
        return id;
      };

      const runCallback = (id, data) => {
        const cb = callbacks.get(id);
        if (cb) cb(data);
      };

      const unregisterCallback = (id) => {
        callbacks.delete(id);
      };

      const listeners = new Map();
      const registerListener = (event, handlerId) => {
        if (!listeners.has(event)) listeners.set(event, []);
        listeners.get(event).push(handlerId);
        return handlerId;
      };

      const unregisterListener = (event, handlerId) => {
        const list = listeners.get(event);
        if (!list) return;
        const index = list.indexOf(handlerId);
        if (index !== -1) list.splice(index, 1);
      };

      const emitEvent = (event, payload) => {
        const list = listeners.get(event) || [];
        for (const id of list) {
          runCallback(id, { event, payload });
        }
      };

      const getTable = (name) => {
        if (name === 'endpoints') return store.endpoints;
        if (name === 'policies') return store.policies;
        if (name === 'jobs') return store.jobs;
        return null;
      };

      const ensureId = (row) => {
        if (!row.id) {
          row.id = (crypto.randomUUID && crypto.randomUUID()) || String(Date.now()) + Math.random();
        }
      };

      const normalizeRows = (rows) => rows.map((r) => clone(r));

      const handleInsert = (sql, vars) => {
        const m = /insert\s+into\s+(\w+)\s*\(([^)]+)\)\s*values\s*\(([^)]+)\)/i.exec(sql);
        if (!m) throw new Error('Mock db_query: unsupported INSERT ' + sql);
        const table = m[1].toLowerCase();
        const cols = m[2].split(',').map((c) => c.trim());
        const rows = getTable(table);
        if (!rows) throw new Error('Mock db_query: unknown table ' + table);

        const row = {};
        for (let i = 0; i < cols.length; i++) {
          row[cols[i]] = maybeJson(vars[i]);
        }
        ensureId(row);
        if (!row.created_at) row.created_at = nowIso();
        if (!row.updated_at) row.updated_at = row.created_at;
        rows.push(row);
        return [{ rowsAffected: 1 }];
      };

      const handleUpdate = (sql, vars) => {
        const cleaned = sql.replace(/\s+/g, ' ').trim();
        const m = /update\s+(\w+)\s+set\s+(.+)\s+where\s+id\s*=\s*\?/i.exec(cleaned);
        if (!m) throw new Error('Mock db_query: unsupported UPDATE ' + sql);
        const table = m[1].toLowerCase();
        const rows = getTable(table);
        if (!rows) throw new Error('Mock db_query: unknown table ' + table);

        const setClause = m[2];
        const parts = setClause.split(',').map((p) => p.trim());
        let vIndex = 0;
        const updates = {};
        for (const part of parts) {
          const param = /^(\w+)\s*=\s*\?$/i.exec(part);
          if (param) {
            updates[param[1]] = maybeJson(vars[vIndex]);
            vIndex += 1;
            continue;
          }
          const nowMatch = /^(\w+)\s*=\s*datetime\((.+)\)$/i.exec(part);
          if (nowMatch) {
            updates[nowMatch[1]] = nowIso();
          }
        }
        const id = vars[vIndex];
        const row = rows.find((r) => r.id === id);
        if (row) Object.assign(row, updates);
        return [{ rowsAffected: row ? 1 : 0 }];
      };

      const handleDelete = (sql, vars) => {
        const m = /delete\s+from\s+(\w+)\s+where\s+id\s*=\s*\?/i.exec(sql);
        if (!m) throw new Error('Mock db_query: unsupported DELETE ' + sql);
        const table = m[1].toLowerCase();
        const rows = getTable(table);
        if (!rows) throw new Error('Mock db_query: unknown table ' + table);
        const id = vars[0];
        const idx = rows.findIndex((r) => r.id === id);
        if (idx !== -1) rows.splice(idx, 1);
        return [{ rowsAffected: idx !== -1 ? 1 : 0 }];
      };

      const handleSelect = (sql, vars) => {
        const lower = sql.toLowerCase();
        if (lower.includes('from endpoints')) {
          let rows = store.endpoints.slice();
          if (lower.includes('where id')) {
            rows = rows.filter((r) => r.id === vars[0]);
          } else if (lower.includes('order by updated_at desc')) {
            rows.sort((a, b) => String(b.updated_at || '').localeCompare(String(a.updated_at || '')));
          } else if (lower.includes('order by name')) {
            rows.sort((a, b) => String(a.name || '').localeCompare(String(b.name || '')));
          }
          return normalizeRows(rows);
        }

        if (lower.includes('from policies')) {
          let rows = store.policies.slice();
          if (lower.includes('where id')) {
            rows = rows.filter((r) => r.id === vars[0]);
          } else if (lower.includes('order by updated_at desc')) {
            rows.sort((a, b) => String(b.updated_at || '').localeCompare(String(a.updated_at || '')));
          }
          if (lower.includes('as _key')) {
            rows = rows.map((r, i) => ({ _key: r.id || i + 1, ...r }));
          }
          return normalizeRows(rows);
        }

        if (lower.includes('from jobs')) {
          let rows = store.jobs.slice();
          if (lower.includes('order by updated_at desc')) {
            rows.sort((a, b) => String(b.updated_at || '').localeCompare(String(a.updated_at || '')));
          }
          return normalizeRows(rows);
        }

        throw new Error('Mock db_query: unsupported SELECT ' + sql);
      };

      const handleDbQuery = (sql, vars) => {
        const text = String(sql || '').trim();
        const lower = text.toLowerCase();
        const v = Array.isArray(vars) ? vars.map(maybeJson) : [];
        if (lower.startsWith('select')) return handleSelect(text, v);
        if (lower.startsWith('insert')) return handleInsert(text, v);
        if (lower.startsWith('update')) return handleUpdate(text, v);
        if (lower.startsWith('delete')) return handleDelete(text, v);
        throw new Error('Mock db_query: unsupported SQL ' + text);
      };

      const handleLogsList = (args) => {
        const level = args && args.level ? String(args.level).toLowerCase() : null;
        const q = args && args.q ? String(args.q).toLowerCase() : '';
        const limit = args && args.limit ? Number(args.limit) : 500;
        let rows = store.logs.slice();
        if (level) rows = rows.filter((r) => String(r.level || '').toLowerCase() === level);
        if (q) {
          rows = rows.filter((r) => {
            const message = String(r.message || '').toLowerCase();
            const fields = JSON.stringify(r.fields || {}).toLowerCase();
            return message.includes(q) || fields.includes(q);
          });
        }
        return normalizeRows(rows.slice(0, limit));
      };

      const handleDialogOpen = () => {
        if (store.dialog.openQueue.length) return store.dialog.openQueue.shift();
        return store.dialog.defaultOpen || null;
      };

      const handleEngineRun = () => {
        const runId = 'run-' + Math.random().toString(36).slice(2, 10);
        emitEvent('nodus://job-state', { runId, state: 'running', ts: nowIso() });
        return runId;
      };

      const invoke = async (cmd, args) => {
        if (cmd === 'db_query') {
          return handleDbQuery(args && args.sql, (args && args.vars) || []);
        }
        if (cmd === 'logs_list') {
          return handleLogsList(args || {});
        }
        if (cmd === 'logging_set_level') {
          store.logLevel = args && args.level ? String(args.level) : 'info';
          return null;
        }
        if (cmd === 'engine_run') {
          return handleEngineRun();
        }
        if (cmd === 'engine_scan' || cmd === 'engine_plan' || cmd === 'engine_cancel') {
          return null;
        }
        if (cmd === 'engine_capsule_emit') {
          return { capsulePath: 'C:\\Nodus\\capsule.zip', receiptHash: 'mock', bytes: 128 };
        }
        if (cmd === 'engine_capsule_verify') {
          return { ok: true, receiptHash: 'mock', details: {} };
        }
        if (cmd === 'plugin:dialog|open') {
          return handleDialogOpen();
        }
        if (cmd === 'plugin:event|listen') {
          return registerListener(args.event, args.handler);
        }
        if (cmd === 'plugin:event|emit') {
          emitEvent(args.event, args.payload);
          return null;
        }
        if (cmd === 'plugin:event|emit_to') {
          emitEvent(args.event, args.payload);
          return null;
        }
        if (cmd === 'plugin:event|unlisten') {
          unregisterListener(args.event, args.eventId);
          return null;
        }
        throw new Error('Mock invoke: unhandled cmd ' + cmd);
      };

      window.__TAURI_INTERNALS__ = window.__TAURI_INTERNALS__ || {};
      window.__TAURI_INTERNALS__.invoke = invoke;
      window.__TAURI_INTERNALS__.transformCallback = transformCallback;
      window.__TAURI_INTERNALS__.unregisterCallback = unregisterCallback;
      window.__TAURI_INTERNALS__.runCallback = runCallback;
      window.__TAURI_INTERNALS__.callbacks = callbacks;

      window.__TAURI_EVENT_PLUGIN_INTERNALS__ = window.__TAURI_EVENT_PLUGIN_INTERNALS__ || {};
      window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregisterListener = unregisterListener;

      window.__TAURI_MOCK__ = {
        store,
        emit: (event, payload) => emitEvent(event, payload),
        queueDialogOpen: (path) => store.dialog.openQueue.push(path),
        setLogs: (logs) => {
          store.logs = clone(logs || []);
        },
      };
    },
    { seed }
  );
}
