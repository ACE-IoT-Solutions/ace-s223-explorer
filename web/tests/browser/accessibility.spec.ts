import { expect, test } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

test('published portal views satisfy automated WCAG A/AA checks', async ({ page }) => {
  const failures: unknown[] = [];
  for (const route of ['learn', 'editor', 'generated', 'glossary', 'quiz']) {
    await page.goto(`./#${route}`);
    if (route === 'editor') await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible();
    if (route === 'generated') await expect(page.getByText('Generated views ready', { exact: false }).first()).toBeVisible();
    const results = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa']).analyze();
    if (results.violations.length) failures.push({ route, violations: results.violations.map(item => ({ id: item.id, nodes: item.nodes.map(node => ({ target: node.target, issue: node.failureSummary })) })) });
  }
  expect(failures).toEqual([]);
});
