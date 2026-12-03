import type { Delivery } from './quiz';

/** Public collection URL only; this is never a place for credentials. */
export function resultEndpoint(value: unknown): string | null {
  if (typeof value !== 'string' || !value.trim()) return null;
  try {
    const url = new URL(value.trim());
    return url.protocol === 'https:' && url.hostname === 'script.google.com' && !url.port && !url.username && !url.password
      && !url.search && !url.hash && /^\/(?:macros\/s|a\/macros\/[A-Za-z0-9.-]+\/s)\/[A-Za-z0-9_-]+\/exec$/.test(url.pathname) ? url.href : null;
  } catch { return null; }
}

export async function deliverResult(endpoint: string, payload: { sessionId: string }, fetcher: typeof fetch = fetch, timeoutMs = 10_000): Promise<Delivery> {
  if (resultEndpoint(endpoint) !== endpoint) return { status: 'unconfirmed', message: 'Results delivery is unavailable.' };
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), timeoutMs);
  try {
    const response = await fetcher(endpoint, { method: 'POST', body: new URLSearchParams({ payload: JSON.stringify(payload) }),
      redirect: 'follow', signal: controller.signal, credentials: 'omit' });
    if (!response.ok || response.type === 'opaque' || response.type === 'opaqueredirect') throw new Error('Unreadable acknowledgement');
    const reply: unknown = await response.json();
    if (!reply || typeof reply !== 'object' || !('ok' in reply) || reply.ok !== true || !('sessionId' in reply) || reply.sessionId !== payload.sessionId) throw new Error('Unconfirmed acknowledgement');
    return { status: 'confirmed', message: 'Results storage confirmed.' };
  } catch {
    return { status: 'unconfirmed', message: 'Results storage is not confirmed. Your round remains in this browser; retry to confirm delivery.' };
  } finally { clearTimeout(timeout); }
}
