/**
 * Zero-Cost Cloudflare Worker + R2 Edge Offload for Poker Trainer Online.
 *
 * Offloads all static frontend assets (HTML/JS/CSS/SVG) from the 1 vCPU VPS to Cloudflare R2
 * + Cloudflare Edge Cache (0 VND/month on Cloudflare Free Tier: 100k req/day + 10 GB R2, $0 egress),
 * while transparently forwarding `/api/*`, `/ws/*` (WebSocket upgrades), and `/healthz` to the VPS origin.
 */
export interface Env {
  ASSETS_BUCKET?: R2Bucket;
  ORIGIN_URL: string;
}

const SECURITY_HEADERS: Record<string, string> = {
  'Strict-Transport-Security': 'max-age=31536000; includeSubDomains; preload',
  'X-Content-Type-Options': 'nosniff',
  'X-Frame-Options': 'SAMEORIGIN',
  'Referrer-Policy': 'strict-origin-when-cross-origin',
  'Permissions-Policy': 'camera=(), microphone=(), geolocation=()',
};

function contentTypeForKey(key: string): string {
  if (key.endsWith('.html')) return 'text/html; charset=utf-8';
  if (key.endsWith('.js')) return 'application/javascript; charset=utf-8';
  if (key.endsWith('.css')) return 'text/css; charset=utf-8';
  if (key.endsWith('.svg')) return 'image/svg+xml';
  if (key.endsWith('.json')) return 'application/json; charset=utf-8';
  if (key.endsWith('.png')) return 'image/png';
  if (key.endsWith('.woff2')) return 'font/woff2';
  return 'application/octet-stream';
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const url = new URL(request.url);
    const isBackendRoute =
      url.pathname.startsWith('/api/') ||
      url.pathname.startsWith('/ws/') ||
      url.pathname === '/healthz';

    // Always proxy WebSocket upgrades and backend API traffic straight to the Rust microservices on VPS
    if (isBackendRoute || request.headers.get('Upgrade')?.toLowerCase() === 'websocket') {
      const origin = new URL(env.ORIGIN_URL);
      const targetUrl = new URL(url.pathname + url.search, origin);
      const proxied = new Request(targetUrl.toString(), request);
      return fetch(proxied);
    }

    // Serve static SPA assets directly from Cloudflare R2 at $0 cost when bucket is bound
    if (env.ASSETS_BUCKET && (request.method === 'GET' || request.method === 'HEAD')) {
      const cleanKey = url.pathname === '/' ? 'index.html' : url.pathname.replace(/^\/+/, '');
      let obj = await env.ASSETS_BUCKET.get(cleanKey);
      let resolvedKey = cleanKey;
      if (!obj && !cleanKey.includes('.')) {
        // SPA client-side route fallback
        obj = await env.ASSETS_BUCKET.get('index.html');
        resolvedKey = 'index.html';
      }
      if (obj) {
        const headers = new Headers(SECURITY_HEADERS);
        headers.set('Content-Type', contentTypeForKey(resolvedKey));
        headers.set(
          'Cache-Control',
          resolvedKey.startsWith('assets/')
            ? 'public, max-age=31536000, immutable'
            : 'public, max-age=60, stale-while-revalidate=300'
        );
        headers.set('ETag', obj.httpEtag);
        return new Response(request.method === 'HEAD' ? null : obj.body, {
          status: 200,
          headers,
        });
      }
    }

    // Fallback to VPS gateway with edge caching
    const origin = new URL(env.ORIGIN_URL);
    const targetUrl = new URL(url.pathname + url.search, origin);
    const resp = await fetch(new Request(targetUrl.toString(), request), {
      cf: { cacheEverything: true, cacheTtl: url.pathname.startsWith('/assets/') ? 31536000 : 60 },
    } as RequestInit);
    const out = new Response(resp.body, resp);
    for (const [k, v] of Object.entries(SECURITY_HEADERS)) {
      out.headers.set(k, v);
    }
    return out;
  },
};
