import { test, expect } from '@playwright/test';

test('loads dashboard and nav', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Jobs' })).toBeVisible();
  await expect(page.locator('nav.navbar')).toBeVisible();
  await expect(page.locator('aside.menu')).toBeVisible();
});

test('routes to Receipts page', async ({ page }) => {
  await page.goto('/');
  await page.goto('/receipts');
  await expect(page.getByRole('heading', { name: 'Receipts' })).toBeVisible();
});
