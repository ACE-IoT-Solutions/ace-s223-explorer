import { expect, test } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

test('published portal views satisfy automated WCAG A/AA checks', async ({ page }) => {
  const failures: unknown[] = [];
  for (const route of ['learn', 'workspace', 'glossary', 'quiz', 'supported']) {
    await page.goto(`./#${route}`);
    if (route === 'workspace') await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:120000});
    const results = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa']).analyze();
    if (results.violations.length) failures.push({ route, violations: results.violations.map(item => ({ id: item.id, nodes: item.nodes.map(node => ({ target: node.target, issue: node.failureSummary })) })) });
  }
  expect(failures).toEqual([]);
});
