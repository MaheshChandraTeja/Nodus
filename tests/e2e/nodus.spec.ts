import { test, expect } from '@playwright/test';
import { installTauriMock } from './utils/tauriMock';

test('endpoints: add, edit, delete local endpoint', async ({ page }) => {
  await installTauriMock(page, {
    endpoints: [],
    dialog: { openQueue: ['C:\\Nodus\\Source'] },
  });

  await page.goto('/endpoints');
  await expect(page.getByText(/No endpoints yet/i)).toBeVisible();

  await page.getByRole('button', { name: /Add Local Endpoint/i }).click();

  await expect(page.getByText('Local (Source)')).toBeVisible();
  await expect(page.getByText('C:\\Nodus\\Source')).toBeVisible();

  const row = page.locator('.endpoints .row').first();
  await row.getByRole('button', { name: /Rename \/ Edit/i }).click();
  await row.getByPlaceholder('Endpoint name').fill('Primary Source');
  await row.locator('select').selectOption('remote');
  await row.getByRole('button', { name: /Save/i }).click();

  await expect(row.getByText('Primary Source')).toBeVisible();
  await expect(row.locator('.tag.kind')).toHaveText('Remote');

  await row.getByRole('button', { name: /^Delete$/i }).click();
  const modal = page.locator('.modal.is-active');
  await modal.getByRole('button', { name: /^Delete$/i }).click();

  await expect(page.getByText(/No endpoints yet/i)).toBeVisible();
});

test('policies: modes, checksum, exclude, keep/trash tags', async ({ page }) => {
  await installTauriMock(page, {
    policies: [
      {
        id: 'pol-mirror',
        mode: 'mirror',
        checksum: 'blake3',
        no_delete_on_source_delete: false,
        trash_on_delete: true,
        filters: { include: ['**/*'], exclude: ['.git/**'] },
        updated_at: '2025-01-01T00:00:00Z',
      },
      {
        id: 'pol-oneway',
        mode: 'one_way',
        checksum: 'blake3',
        no_delete_on_source_delete: true,
        trash_on_delete: false,
        filters: { include: ['**/*.txt'], exclude: ['tmp/**'] },
        updated_at: '2025-01-02T00:00:00Z',
      },
      {
        id: 'pol-bi',
        mode: 'bidirectional',
        checksum: 'blake3',
        no_delete_on_source_delete: true,
        trash_on_delete: true,
        filters: { include: ['**/*'], exclude: [] },
        updated_at: '2025-01-03T00:00:00Z',
      },
    ],
  });

  await page.goto('/policies');

  await expect(page.getByText('Mode: Mirror')).toBeVisible();
  await expect(page.getByText(/Mode: One_way/i)).toBeVisible();
  await expect(page.getByText(/Mode: Bidirectional/i)).toBeVisible();

  await expect(page.getByText('Checksum: blake3')).toHaveCount(3);
  await expect(page.getByText('Keep on Source Delete')).toHaveCount(2);
  await expect(page.getByText('Trash on Delete')).toHaveCount(2);

  await expect(page.getByText('**/*.txt')).toBeVisible();
  await expect(page.getByText('tmp/**')).toBeVisible();
});

test('jobs: create with bidirectional policy and verify policy details', async ({ page }) => {
  await installTauriMock(page, {
    endpoints: [
      {
        id: 'ep-src',
        name: 'Source',
        kind: 'local',
        config: { path: 'C:\\Nodus\\Source' },
        updated_at: '2025-01-01T00:00:00Z',
      },
      {
        id: 'ep-dst',
        name: 'Dest',
        kind: 'local',
        config: { path: 'C:\\Nodus\\Dest' },
        updated_at: '2025-01-01T00:00:00Z',
      },
    ],
  });

  await page.goto('/jobs/new');

  await page.fill('#job-name', 'Bidirectional Sync');
  await page.getByRole('button', { name: 'Next' }).click();

  await expect(page.locator('#job-src option[value="ep-src"]')).toHaveCount(1);
  await expect(page.locator('#job-dst option[value="ep-dst"]')).toHaveCount(1);
  await page.selectOption('#job-src', 'ep-src');
  await page.selectOption('#job-dst', 'ep-dst');
  await page.getByRole('button', { name: 'Next' }).click();

  await page.selectOption('#mode', 'bidirectional');
  await page.getByLabel('No delete on source delete').check();
  await page.getByLabel('Trash on delete (quarantine)').uncheck();
  await page.fill('#exclude', '.git/**, node_modules/**, tmp/**');

  await page.getByRole('button', { name: /Create Job/i }).click();
  await expect(page.getByText(/Job created/i)).toBeVisible();

  await page.getByRole('link', { name: 'Jobs' }).click();
  await expect(page.getByRole('heading', { name: 'Jobs' })).toBeVisible();

  const jobRow = page.locator('tbody tr').first();
  await expect(jobRow.getByText('Bidirectional Sync')).toBeVisible();
  await expect(jobRow.getByText(/Mode: bidirectional/i)).toBeVisible();
  await expect(jobRow.getByText(/Checksum: blake3/i)).toBeVisible();

  await page.getByRole('link', { name: 'Policies' }).click();
  await expect(page.getByRole('heading', { name: 'Policies' })).toBeVisible();

  await expect(page.getByText(/Mode: Bidirectional/i)).toBeVisible();
  await expect(page.getByText('Keep on Source Delete')).toHaveCount(1);
  await expect(page.getByText('Trash on Delete')).toHaveCount(0);
  await expect(page.getByText('tmp/**')).toBeVisible();
});

test('logs: filters, levels, and live events', async ({ page }) => {
  await installTauriMock(page, {
    logs: [
      { id: 1, ts: '2025-01-01T00:00:00Z', level: 'info', message: 'Job started' },
      { id: 2, ts: '2025-01-01T00:00:01Z', level: 'warn', message: 'Slow transfer' },
      { id: 3, ts: '2025-01-01T00:00:02Z', level: 'error', message: 'Disk full' },
      { id: 4, ts: '2025-01-01T00:00:03Z', level: 'debug', message: 'Debug trace' },
      { id: 5, ts: '2025-01-01T00:00:04Z', level: 'trace', message: 'Trace event' },
    ],
  });

  await page.goto('/logs');
  await expect(page.getByText('Job started')).toBeVisible();

  const rows = page.locator('.loglist .row');
  await expect(rows).toHaveCount(3);

  await page.getByRole('button', { name: 'DEBUG' }).click();
  await expect(rows).toHaveCount(4);

  await page.getByRole('button', { name: 'TRACE' }).click();
  await expect(rows).toHaveCount(5);

  const search = page.getByLabel('Filter log messages');
  await search.fill('disk');
  await expect(rows).toHaveCount(1);
  await expect(page.getByText('Disk full')).toBeVisible();

  await search.fill('');
  await expect(rows).toHaveCount(5);

  await page.evaluate(() => {
    (window as any).__TAURI_MOCK__.emit('nodus://job-log', {
      level: 'INFO',
      message: 'Live log entry',
      ts: new Date().toISOString(),
    });
  });

  await expect(page.locator('.loglist .cell.msg', { hasText: 'Live log entry' })).toBeVisible();
});
