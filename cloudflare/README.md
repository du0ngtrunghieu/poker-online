# Cloudflare Worker + R2 Zero-Cost Edge Offload

This optional package offloads all static frontend assets (`web/dist/*`) from the 1 vCPU VPS to **Cloudflare Workers + R2** at **$0/month** (Cloudflare Free Tier: 100,000 Worker requests/day, 10 GB R2 storage, $0 egress), leaving the VPS Rust microservices dedicated purely to real-time WebSocket poker rooms and API calls.

## One-time Setup (Owner with Cloudflare Token)
```bash
npm install -g wrangler
wrangler login

# 1. Create R2 bucket (free tier)
wrangler r2 bucket create poker-trainer-assets

# 2. Build frontend & upload hashed assets to R2
npm --prefix ../web run build
for f in $(find ../web/dist -type f); do
  key="${f#../web/dist/}"
  wrangler r2 object put "poker-trainer-assets/$key" --file "$f"
done

# 3. Uncomment [[r2_buckets]] in wrangler.toml and deploy Worker
wrangler deploy
```
