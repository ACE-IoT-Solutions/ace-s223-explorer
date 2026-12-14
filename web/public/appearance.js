/* Apply the host preference before styles paint, including standalone pages. */
(() => {
  const key = 'ace-s223-appearance';
  const system = matchMedia('(prefers-color-scheme: light)');
  const valid = value => ['system', 'light', 'dark'].includes(value);
  let preference = 'system';
  try { const saved = localStorage.getItem(key); if (valid(saved)) preference = saved; } catch {}
  function apply() {
    document.documentElement.dataset.aceAppearance = preference;
    document.documentElement.dataset.aceTheme = preference === 'system' ? (system.matches ? 'light' : 'dark') : preference;
  }
  window.addEventListener('ace-appearance-change', event => {
    if (!valid(event.detail)) return;
    preference = event.detail;
    try { localStorage.setItem(key, preference); } catch {}
    apply();
  });
  window.addEventListener('storage', event => {
    if (event.key !== key) return;
    preference = valid(event.newValue) ? event.newValue : 'system';
    apply();
  });
  system.addEventListener('change', apply);
  apply();
})();
