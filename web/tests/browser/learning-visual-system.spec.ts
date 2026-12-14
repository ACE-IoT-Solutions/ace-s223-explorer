import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';

test('shared learning controls preserve keyboard, disabled and semantic-theme states on narrow screens', async ({ page }) => {
  await page.route(/^https:\/\/script\.google\.com\//, route => route.abort());
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto('./#quiz');
  const remote=await page.getByRole('textbox',{name:'Email address'}).count()>0;
  const start = page.getByRole('button', { name: remote?'Start quiz':'Start practice', exact: true });
  await expect(start).toHaveClass(/ace-button--primary/);
  if(remote){
   await expect(start).toBeDisabled();const email=page.getByRole('textbox',{name:'Email address'});await expect(email).toHaveClass(/ace-input/);await email.fill('learner@example.invalid');const consent=page.getByRole('checkbox');await consent.focus();await page.keyboard.press('Space');await expect(consent).toBeChecked();
  }else{
   await page.getByRole('combobox',{name:'Practice lesson',exact:true}).selectOption('lesson-1');
   await page.getByRole('combobox',{name:'Practice topic',exact:true}).selectOption('controls');await expect(start).toBeDisabled();
   await page.getByRole('combobox',{name:'Practice lesson',exact:true}).selectOption('');await page.getByRole('combobox',{name:'Practice topic',exact:true}).selectOption('');
  }
  await expect(start).toBeEnabled();
  for (const theme of ['light', 'dark']) {
    await page.evaluate(value => { document.documentElement.dataset.aceTheme = value; }, theme);
    const colors = await start.evaluate(button => {
      const style = getComputedStyle(button);
      const probe = document.createElement('span');
      probe.style.backgroundColor = 'var(--ace-primary)';
      button.append(probe);
      const primary = getComputedStyle(probe).backgroundColor;
      probe.remove();
      return { actual: style.backgroundColor, primary };
    });
    expect(colors.actual).toBe(colors.primary);
    if (theme === 'light') {
      await page.waitForTimeout(200);
      await page.evaluate(() => scrollTo({ top: 0, behavior: 'instant' }));
      await page.screenshot({ path: fileURLToPath(new URL('../../../verification/c-visual-quiz-light-mobile.png', import.meta.url)), fullPage: true });
    }
  }
  await start.click();
  await expect(page.locator('.question-tags .ace-badge')).toHaveCount(2);
  const check = page.getByRole('button', { name: 'Check answer', exact: true });
  await expect(check).toBeDisabled();
  await page.getByRole('radio').first().check();
  await check.click();
  await expect(page.getByRole('radio').first()).toBeDisabled();
  await expect(page.locator('.quiz-answer .ace-badge').first()).toBeVisible();
  await expect.poll(() => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.evaluate(() => scrollTo({ top: 0, behavior: 'instant' }));
  await page.screenshot({ path: fileURLToPath(new URL('../../../verification/c-visual-quiz-mobile.png', import.meta.url)), fullPage: true });

  await page.goto('./#learn/lesson-4');
  await expect(page.locator('.lesson-choice[aria-current="page"]')).toHaveClass(/ace-button--secondary/);
  await expect(page.getByRole('button', { name: 'Run model checks', exact: true })).toHaveClass(/ace-button--secondary/);
  await page.goto('./#glossary');
  const search = page.getByRole('searchbox', { name: 'Search terms' });
  await expect(search).toHaveClass(/ace-input/);
  await search.fill('ConnectionPoint');
  await expect(page.locator('.glossary-card')).not.toHaveCount(0);
  await page.goto('./#supported');
  await expect(page.getByRole('link', { name: 'Download coverage data' })).toHaveClass(/ace-button--secondary/);
  await expect.poll(() => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
});
