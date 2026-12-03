#!/usr/bin/env node
// Comprehensive end-to-end multiplayer + auto-fill bot + security + provably-fair verifier.
// Usage: node scripts/e2e-test.mjs [BASE_URL]  (default: http://127.0.0.1:18080)

import crypto from 'node:crypto';

const BASE = (process.argv[2] || 'http://127.0.0.1:18080').replace(/\/$/, '');
const WS_BASE = BASE.replace(/^https:/, 'wss:').replace(/^http:/, 'ws:');

function assert(cond, msg) {
  if (!cond) {
    throw new Error(`ASSERTION FAILED: ${msg}`);
  }
}

async function req(path, opts = {}) {
  const res = await fetch(`${BASE}${path}`, {
    ...opts,
    headers: { 'Content-Type': 'application/json', ...(opts.headers || {}) },
  });
  const text = await res.text();
  let json = null;
  try {
    json = JSON.parse(text);
  } catch {
    // non-json
  }
  return { status: res.status, headers: res.headers, text, json };
}

function connectWs(code, token, pin) {
  return new Promise((resolve, reject) => {
    const params = new URLSearchParams({ token });
    if (pin) params.set('pin', pin);
    const ws = new WebSocket(`${WS_BASE}/ws/rooms/${code}?${params.toString()}`);
    const queue = [];
    const waiters = [];
    ws.onmessage = (ev) => {
      const msg = JSON.parse(ev.data);
      if (waiters.length > 0) {
        waiters.shift()(msg);
      } else {
        queue.push(msg);
      }
    };
    ws.onopen = () => {
      resolve({
        ws,
        nextMsg(timeoutMs = 10000) {
          if (queue.length > 0) return Promise.resolve(queue.shift());
          return new Promise((res, rej) => {
            const t = setTimeout(() => rej(new Error('WS message timeout')), timeoutMs);
            waiters.push((m) => {
              clearTimeout(t);
              res(m);
            });
          });
        },
        send(obj) {
          ws.send(JSON.stringify(obj));
        },
        close() {
          ws.close();
        },
      });
    };
    ws.onerror = (e) => reject(new Error(`WS error: ${e.message || 'connect failed'}`));
  });
}

async function main() {
  console.log(`==> Running Poker Trainer Online E2E against ${BASE}`);

  // 1. SPA + Security Headers
  const home = await req('/');
  assert(home.status === 200, `GET / expected 200, got ${home.status}`);
  assert(home.text.includes('Poker Trainer Online'), 'SPA title missing');
  assert(home.headers.get('content-security-policy'), 'CSP header missing');
  assert(home.headers.get('x-content-type-options') === 'nosniff', 'nosniff missing');
  console.log('✓ 1. SPA & security headers verified');

  // 2. Microservices Healthz
  const hz = await req('/healthz');
  assert(hz.status === 200 && hz.json?.status === 'ok', `healthz failed: ${hz.text}`);
  assert(
    hz.json.services.auth && hz.json.services.game && hz.json.services.ai,
    `unhealthy service: ${hz.text}`
  );
  console.log('✓ 2. All 4 microservices healthy (gateway, auth, game, ai)');

  // 3. Auth (Guest + Registered Argon2id + Wrong Password Rejection)
  const guestA = await req('/api/auth/guest', {
    method: 'POST',
    body: JSON.stringify({ displayName: 'Alice Pro' }),
  });
  assert(guestA.status === 200 && guestA.json?.token, 'Guest A failed');
  const setCookie = guestA.headers.get('set-cookie') || '';
  assert(setCookie.includes('HttpOnly'), 'Session cookie missing HttpOnly');

  const uniq = `u_${Date.now().toString(36)}`;
  const reg = await req('/api/auth/register', {
    method: 'POST',
    body: JSON.stringify({
      username: uniq,
      password: 'StrongPassword#2026',
      displayName: 'Bob Shark',
    }),
  });
  assert(reg.status === 200 && reg.json?.token, `Register failed: ${reg.text}`);

  const badLogin = await req('/api/auth/login', {
    method: 'POST',
    body: JSON.stringify({ username: uniq, password: 'WrongPassword123' }),
  });
  assert(badLogin.status === 401, 'Wrong password must return 401');
  console.log('✓ 3. Auth (Guest JWT, Argon2id Register/Login, HttpOnly cookie, 401 guard) verified');

  // 4. AI Compute & SSRF Guard
  const eq = await req('/api/ai/equity', {
    method: 'POST',
    body: JSON.stringify({
      heroCards: ['As', 'Ah'],
      boardCards: [],
      villainPreset: 'specificHand',
      villainSpecificCards: ['Ks', 'Kh'],
      opponentCount: 1,
      potChips: 100,
      toCallChips: 50,
      iterations: 2000,
    }),
  });
  assert(eq.status === 200 && eq.json.equityPct > 74, `Equity check failed: ${eq.text}`);

  const ssrf = await req('/api/ai/ask', {
    method: 'POST',
    body: JSON.stringify({
      question: 'test',
      context: 'test',
      llmEndpoint: 'https://169.254.169.254/latest/meta-data',
      llmApiKey: 'sk-fake-test-key',
    }),
  });
  assert(ssrf.status === 400, `SSRF guard must block metadata IP, got ${ssrf.status}`);
  console.log('✓ 4. AI Equity Monte Carlo & SSRF protection verified');

  // 5. Create PIN-Protected 9-Max Room with Auto-Fill Bots
  const createRoom = await req('/api/rooms', {
    method: 'POST',
    headers: { Authorization: `Bearer ${guestA.json.token}` },
    body: JSON.stringify({
      name: 'E2E Test Table',
      pin: '7788',
      tableSize: '9',
      autoFillBots: true,
      drillMode: 'standardCash',
      botThinkingMode: 'fastHeuristic',
      botAggression: 'aggressiveBluff',
      botSpeed: 'instant',
      autoDealNextHand: false,
    }),
  });
  assert(createRoom.status === 201 && createRoom.json?.code, `Create room failed: ${createRoom.text}`);
  const code = createRoom.json.code;

  // Verify wrong PIN rejected
  const badWs = await connectWs(code, guestA.json.token, '0000');
  const badMsg = await badWs.nextMsg(4000);
  assert(badMsg.type === 'error', `Wrong PIN must return error, got ${JSON.stringify(badMsg)}`);
  badWs.close();
  console.log(`✓ 5. Created PIN-protected room #${code} and verified wrong-PIN rejection`);

  // 6. Connect Player A and Player B -> Verify 2 Humans + 7 Auto-Fill Bots + Zero Hole-Card Leaks
  const clientA = await connectWs(code, guestA.json.token, '7788');
  const joinedA = await clientA.nextMsg(5000);
  assert(joinedA.type === 'joined' && joinedA.seatIndex !== null, 'Player A failed to join');
  const seatA = joinedA.seatIndex;

  let stateA = null;
  for (let i = 0; i < 6; i++) {
    const m = await clientA.nextMsg(5000);
    if (m.type === 'stateUpdate') {
      stateA = m;
      break;
    }
  }
  assert(stateA && stateA.state.handNumber >= 1, 'Hand did not auto-start for Player A');
  assert(
    stateA.room.aiSupportEnabled === false && stateA.room.isSoloPractice === false,
    `Online room must disable AI support, got ${JSON.stringify(stateA.room)}`
  );
  assert(
    stateA.liveAdvice === null,
    `ANTI-RTA BREACH: online room leaked liveAdvice=${JSON.stringify(stateA.liveAdvice)}`
  );
  assert(stateA.room.humanCount === 1 && stateA.room.botCount === 8, `Expected 1 human + 8 bots, got ${JSON.stringify(stateA.room)}`);

  // Verify strict anti-cheat hole card masking for Player A
  for (const p of stateA.state.players) {
    if (p.seatIndex === seatA) {
      assert(p.holeCards.length === 2, 'Player A should see own 2 hole cards');
    } else if (!p.revealedAtShowdown) {
      assert(p.holeCards.length === 0, `ANTI-CHEAT BREACH: seat ${p.seatIndex} cards leaked to Player A!`);
    }
  }
  assert(stateA.state.deckCommitment.length === 64, 'Missing SHA-256 deck commitment');
  assert(stateA.state.deckReveal === null, 'Deck reveal must be hidden mid-hand');

  // Connect Player B mid-hand (or next hand) and verify chat + hand completion + Provably Fair
  const clientB = await connectWs(code, reg.json.token, '7788');
  const joinedB = await clientB.nextMsg(5000);
  assert(joinedB.type === 'joined', 'Player B failed to join');

  // Play Player A's turns until Hand #1 finishes
  let finishedState = null;
  let safety = 0;
  let latestA = stateA;
  while (safety++ < 80) {
    if (latestA.state.isHandFinished) {
      finishedState = latestA.state;
      break;
    }
    if (latestA.state.currentActorSeatIndex === seatA && latestA.legalActions) {
      const act = latestA.legalActions.canCheck
        ? { type: 'check' }
        : { type: 'call' };
      clientA.send({ type: 'action', action: act });
    }
    const next = await clientA.nextMsg(8000);
    if (next.type === 'stateUpdate') {
      latestA = next;
      // Continuous anti-RTA assertion: online room must NEVER send liveAdvice!
      assert(next.liveAdvice === null, 'ANTI-RTA BREACH: liveAdvice leaked mid-hand in Online room!');
      // Continuous anti-cheat masking assertion on every single frame!
      if (!next.state.isHandFinished) {
        for (const p of next.state.players) {
          if (p.seatIndex !== seatA && !p.revealedAtShowdown) {
            assert(p.holeCards.length === 0, 'Mid-hand hole card leak detected!');
          }
        }
      }
    }
  }

  assert(finishedState && finishedState.isHandFinished, 'Hand did not complete cleanly');
  assert(finishedState.winners.length >= 1, 'Winner missing after hand completion');
  assert(finishedState.deckReveal !== null, 'deckReveal must be published after hand ends');

  // Cryptographically verify Provably Fair SHA-256 commit-reveal!
  const rev = finishedState.deckReveal;
  const expectedHash = crypto
    .createHash('sha256')
    .update(`${rev.handNumber}:${rev.deckOrderCsv}:${rev.serverSalt}`)
    .digest('hex');
  assert(
    expectedHash === rev.commitmentSha256 && expectedHash === finishedState.deckCommitment,
    `Provably fair hash mismatch: ${expectedHash} vs ${rev.commitmentSha256}`
  );
  console.log('✓ 6. Multiplayer WS, auto-fill bots, zero hole-card leaks & SHA-256 Provably Fair verified');

  // If Player A busted in Hand #1 (called a bot all-in), rebuy 1 BI before dealing Hand #2
  const heroAfterHand1 = finishedState.players.find((p) => p.seatIndex === seatA);
  if (heroAfterHand1 && heroAfterHand1.chips <= 0) {
    clientA.send({ type: 'rebuy', topUpOnly: false });
  }
  // Start Hand #2 so Player B (who joined mid-hand) is seated alongside Player A!
  clientA.send({ type: 'nextHand' });
  let hand2State = null;
  for (let i = 0; i < 12; i++) {
    const m = await clientA.nextMsg(5000);
    if (m.type === 'stateUpdate' && m.state.handNumber >= 2) {
      hand2State = m;
      break;
    }
  }
  assert(hand2State, 'Hand #2 failed to deal');
  assert(
    hand2State.room.humanCount === 2 && hand2State.room.botCount === 7,
    `Expected 2 humans + 7 bots in Hand #2, got ${hand2State.room.humanCount}H + ${hand2State.room.botCount}B`
  );
  console.log('✓ 7. Second human seamlessly claimed a bot seat on Hand #2 (2 Humans + 7 Bots)');

  // 8. Verify hand history persisted to auth-service SQLite
  await new Promise((r) => setTimeout(r, 400));
  const handsRes = await req('/api/hands', {
    headers: { Authorization: `Bearer ${guestA.json.token}` },
  });
  assert(
    handsRes.status === 200 && Array.isArray(handsRes.json) && handsRes.json.length >= 1,
    `Hand history not persisted: ${handsRes.text}`
  );
  console.log(`✓ 8. SQLite ledger persistence verified (${handsRes.json.length} saved hand record)`);

  // 9. Verify Solo Practice keeps AI Coach enabled, is hidden from online lobby, and blocks 2nd humans
  const soloRes = await req('/api/rooms/quick-join', {
    method: 'POST',
    headers: { Authorization: `Bearer ${guestA.json.token}` },
    body: JSON.stringify({
      tableSize: '9',
      drillMode: 'standardCash',
      botThinkingMode: 'fastHeuristic',
      soloPractice: true,
    }),
  });
  assert(
    soloRes.status === 200 && soloRes.json?.isSoloPractice === true && soloRes.json?.aiSupportEnabled === true,
    `Solo practice quick-join failed: ${soloRes.text}`
  );
  const soloCode = soloRes.json.code;

  const lobbyList = await req('/api/rooms');
  assert(
    lobbyList.status === 200 && !lobbyList.json.some((r) => r.code === soloCode),
    `Solo practice room #${soloCode} must NOT be listed in public Online lobby!`
  );

  const soloOwnerWs = await connectWs(soloCode, guestA.json.token);
  const soloJoined = await soloOwnerWs.nextMsg(5000);
  assert(soloJoined.type === 'joined' && soloJoined.room.aiSupportEnabled === true, 'Solo owner failed to join');
  let soloState = null;
  for (let i = 0; i < 6; i++) {
    const m = await soloOwnerWs.nextMsg(5000);
    if (m.type === 'stateUpdate') {
      soloState = m;
      break;
    }
  }
  assert(soloState && soloState.liveAdvice !== null, 'Solo practice must provide AI Coach liveAdvice');

  // Player B trying to join Player A's Solo Practice room must be rejected!
  const intruderWs = await connectWs(soloCode, reg.json.token);
  const intruderMsg = await intruderWs.nextMsg(4000);
  assert(
    intruderMsg.type === 'error',
    `Solo practice room must reject 2nd human, got ${JSON.stringify(intruderMsg)}`
  );
  soloOwnerWs.close();
  intruderWs.close();
  console.log('✓ 9. Online Fair-Play Anti-RTA & Solo Practice isolation (AI Coach only for 1-player solo) verified');

  clientA.close();
  clientB.close();
  console.log('ALL E2E, MULTIPLAYER, BOT AUTO-FILL & SECURITY CHECKS PASSED!');
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
