import React, { useCallback, useEffect, useRef, useState } from 'react';
import { ShieldCheck, Target, X } from 'lucide-react';
import type {
  ActionSpotlight,
  AppWorkspace,
  ChipFlightCue,
  CoachAdvice,
  CustomTrainingScenario,
  DecisionGrade,
  DrillMode,
  GameConfig,
  GameState,
  HandRecord,
  LegalActions,
  PersonalizedLearningPlan,
  PlayerAction,
  PreAction,
  RoomSummary,
  ServerWsMessage,
  SessionStats,
  SidebarTab,
  TableChatEntry,
  UserProfile,
} from './types/poker';
import { api, buildRoomWsUrl } from './api/client';
import { soundManager } from './audio/soundManager';
import { TopStatusBar } from './components/TopStatusBar';
import { HomeHub } from './components/HomeHub';
import { PokerTable } from './components/PokerTable';
import { ActionBar, computeQuickBetPresets } from './components/ActionBar';
import { AICoachSidebar } from './components/AICoachSidebar';
import { TrainingHub } from './components/TrainingHub';
import { EquityCalculator } from './components/EquityCalculator';
import { HandReview } from './components/HandReview';
import { MultiplayerModal } from './components/MultiplayerModal';
import { SettingsModal } from './components/SettingsModal';
import { AuthModal } from './components/AuthModal';

const DEFAULT_CONFIG: GameConfig = {
  language: 'vi',
  themeMode: 'dark',
  tableConcept: 'monteCarloEmerald',
  cardDeckStyle: 'royalVelvet',
  tableSize: '9',
  drillMode: 'standardCash',
  botSpeed: 'normal',
  botAggression: 'aggressiveBluff',
  botThinkingMode: 'smartHybrid',
  coachMode: 'guidedLive',
  fourColorDeck: true,
  showBotArchetypes: true,
  showBotHud: true,
  autoRebuyBots: true,
  autoDealNextHand: false,
  soundEnabled: true,
  revealBotCardsAtEnd: true,
};

const EMPTY_STATS: SessionStats = {
  totalHands: 0,
  heroNetChips: 0,
  heroHud: {
    handsPlayed: 0,
    handsWon: 0,
    vpipHands: 0,
    pfrHands: 0,
    threeBetOpps: 0,
    threeBetCount: 0,
    cbetOpps: 0,
    cbetCount: 0,
    foldToCbetOpps: 0,
    foldToCbetCount: 0,
    betsAndRaises: 0,
    calls: 0,
    sawFlop: 0,
    wentToShowdown: 0,
    wonAtShowdown: 0,
  },
  decisionGrades: [],
  bankrollHistory: [],
  playerWinrates: [],
  completedLessonIds: [],
};

export function App() {
  const [workspace, setWorkspace] = useState<AppWorkspace>('home');
  const [user, setUser] = useState<UserProfile | null>(null);
  const [token, setToken] = useState<string>('');
  const [config, setConfig] = useState<GameConfig>(DEFAULT_CONFIG);
  const [stats, setStats] = useState<SessionStats>(EMPTY_STATS);
  const [handHistory, setHandHistory] = useState<HandRecord[]>([]);
  const [plan, setPlan] = useState<PersonalizedLearningPlan | null>(null);
  const [rooms, setRooms] = useState<RoomSummary[]>([]);

  // Active Room & Live Table State
  const [activeRoom, setActiveRoom] = useState<RoomSummary | null>(null);
  const [gameState, setGameState] = useState<GameState | null>(null);
  const [viewerSeatIndex, setViewerSeatIndex] = useState<number | null>(null);
  const [legalActions, setLegalActions] = useState<LegalActions | null>(null);
  const [projectedLegalActions, setProjectedLegalActions] = useState<LegalActions | null>(null);
  const [currentRaiserSeat, setCurrentRaiserSeat] = useState<number | null>(null);
  const [actionSpotlight, setActionSpotlight] = useState<ActionSpotlight | null>(null);
  const [flyingChips, setFlyingChips] = useState<ChipFlightCue[]>([]);
  const [botDramaBySeat, setBotDramaBySeat] = useState<Record<number, string>>({});
  const [thinkingAiSeat, setThinkingAiSeat] = useState<number | null>(null);
  const [turnDeadlineMs, setTurnDeadlineMs] = useState<number | null>(null);
  const [turnTotalMs, setTurnTotalMs] = useState<number | null>(null);
  const [autoNextHandMs, setAutoNextHandMs] = useState<number | null>(null);
  const [liveAdvice, setLiveAdvice] = useState<CoachAdvice | null>(null);
  const [isPreviewAdvice, setIsPreviewAdvice] = useState(false);
  const [activeScenario, setActiveScenario] = useState<CustomTrainingScenario | null>(null);
  const [pendingJoinNextHand, setPendingJoinNextHand] = useState(false);
  const [isFastForwarding, setIsFastForwarding] = useState(false);
  const [chatMessages, setChatMessages] = useState<TableChatEntry[]>([]);
  const [lastDecisionGrade, setLastDecisionGrade] = useState<DecisionGrade | null>(null);
  const [wsError, setWsError] = useState<string | null>(null);

  // UI controls
  const [isSidebarVisible, setIsSidebarVisible] = useState(true);
  const [sidebarTab, setSidebarTab] = useState<SidebarTab>('coach');
  const [examHintRevealed, setExamHintRevealed] = useState(false);
  const [raiseAmount, setRaiseAmount] = useState(30);
  const [pendingPreAction, setPendingPreAction] = useState<PreAction | null>(null);
  const [preActionRaiseAmount, setPreActionRaiseAmount] = useState(30);
  const [selectedLessonId, setSelectedLessonId] = useState('pos-rfi-fullring');
  const [selectedReviewHandId, setSelectedReviewHandId] = useState<string | null>(null);
  const [showMultiplayer, setShowMultiplayer] = useState(false);
  const [showSettings, setShowSettings] = useState(false);
  const [showAuth, setShowAuth] = useState(false);
  const [llmSettings, setLlmSettings] = useState({ endpoint: '', model: '', apiKey: '' });

  const wsRef = useRef<WebSocket | null>(null);
  const prevHandNumRef = useRef<number>(0);
  const prevActionSeqRef = useRef<number>(0);
  const prevFinishedRef = useRef<boolean>(true);
  const soundEnabledRef = useRef<boolean>(true);
  soundEnabledRef.current = config.soundEnabled;

  // Apply Dark / Light / System Theme to <html>
  useEffect(() => {
    const root = document.documentElement;
    const isDark =
      config.themeMode === 'dark' ||
      (config.themeMode === 'system' &&
        window.matchMedia('(prefers-color-scheme: dark)').matches);
    root.classList.toggle('dark', isDark);
  }, [config.themeMode]);

  const refreshRooms = useCallback(() => {
    api.listRooms().then(setRooms).catch(() => {});
  }, []);

  const refreshUserData = useCallback(async () => {
    try {
      const [st, hands] = await Promise.all([api.getStats(), api.getHands()]);
      setStats(st);
      setHandHistory(hands);
      const p = await api.getAcademy(st);
      setPlan(p);
    } catch {
      // ignore
    }
  }, []);

  const sendWs = useCallback((payload: unknown) => {
    if (wsRef.current && wsRef.current.readyState === WebSocket.OPEN) {
      wsRef.current.send(JSON.stringify(payload));
    }
  }, []);

  const connectToRoom = useCallback(
    (code: string, authTok: string, pin?: string, spectate?: boolean) => {
      if (wsRef.current) {
        wsRef.current.close();
        wsRef.current = null;
      }
      setWsError(null);
      setPendingPreAction(null);
      setLastDecisionGrade(null);

      const url = buildRoomWsUrl(code, authTok, pin, spectate);
      const ws = new WebSocket(url);
      wsRef.current = ws;

      const pingId = window.setInterval(() => {
        if (ws.readyState === WebSocket.OPEN) {
          ws.send(JSON.stringify({ type: 'ping' }));
        }
      }, 20000);

      ws.onmessage = (ev) => {
        try {
          const msg = JSON.parse(ev.data) as ServerWsMessage;
          if (msg.type === 'joined') {
            setActiveRoom(msg.room);
            setViewerSeatIndex(msg.seatIndex);
            setChatMessages(msg.chat);
            if (!msg.room.aiSupportEnabled) {
              setLiveAdvice(null);
              setLastDecisionGrade(null);
              setPendingPreAction((cur) => (cur?.kind === 'followAI' ? null : cur));
              setSidebarTab((cur) => (cur === 'coach' || cur === 'range' ? 'history' : cur));
            }
            setWorkspace('table');
            window.history.replaceState(null, '', `/?room=${msg.room.code}`);
          } else if (msg.type === 'error') {
            setWsError(msg.message);
          } else if (msg.type === 'stateUpdate') {
            setActiveRoom(msg.room);
            setGameState(msg.state);
            setViewerSeatIndex(msg.viewerSeatIndex);
            setLegalActions(msg.legalActions);
            setProjectedLegalActions(msg.projectedLegalActions);
            setCurrentRaiserSeat(msg.currentRaiserSeat);
            setActionSpotlight(msg.actionSpotlight);
            setBotDramaBySeat(msg.botDramaBySeat);
            setThinkingAiSeat(msg.thinkingAiSeat);
            setTurnDeadlineMs(msg.turnDeadlineMs);
            setTurnTotalMs(msg.turnTotalMs);
            setAutoNextHandMs(msg.autoNextHandMs);
            if (msg.room.aiSupportEnabled) {
              setLiveAdvice(msg.liveAdvice);
              setIsPreviewAdvice(msg.isPreviewAdvice);
            } else {
              setLiveAdvice(null);
              setIsPreviewAdvice(false);
              setLastDecisionGrade(null);
              setPendingPreAction((cur) => (cur?.kind === 'followAI' ? null : cur));
              setSidebarTab((cur) => (cur === 'coach' || cur === 'range' ? 'history' : cur));
            }
            setActiveScenario(msg.activeScenario);
            setPendingJoinNextHand(msg.pendingJoinNextHand);
            setIsFastForwarding(msg.isFastForwarding);

            if (msg.chipCues.length > 0) {
              setFlyingChips((prev) => [...prev, ...msg.chipCues]);
            }

            // Sound effects synced to state transitions
            if (msg.state.handNumber !== prevHandNumRef.current) {
              prevHandNumRef.current = msg.state.handNumber;
              prevActionSeqRef.current = msg.state.actionSeq;
              prevFinishedRef.current = msg.state.isHandFinished;
              setExamHintRevealed(false);
              setLastDecisionGrade(null);
              setPendingPreAction(null);
              soundManager.play('deal', soundEnabledRef.current);
            } else if (msg.state.isHandFinished && !prevFinishedRef.current) {
              prevFinishedRef.current = true;
              soundManager.play('win', soundEnabledRef.current);
            } else if (msg.state.actionSeq !== prevActionSeqRef.current) {
              prevActionSeqRef.current = msg.state.actionSeq;
              const last = msg.state.actionLog[msg.state.actionLog.length - 1];
              if (last) {
                if (last.action.type === 'fold') soundManager.play('fold', soundEnabledRef.current);
                else if (last.action.type === 'check')
                  soundManager.play('check', soundEnabledRef.current);
                else soundManager.play('chip', soundEnabledRef.current);
              }
            }
          } else if (msg.type === 'decisionGraded') {
            setLastDecisionGrade(msg.grade);
          } else if (msg.type === 'chatBroadcast') {
            setChatMessages((prev) => [...prev.slice(-59), msg.entry]);
          } else if (msg.type === 'handCompleted') {
            setHandHistory((prev) => [msg.record, ...prev.slice(0, 79)]);
            void refreshUserData();
          }
        } catch {
          // ignore malformed frames
        }
      };

      ws.onclose = () => {
        window.clearInterval(pingId);
      };
    },
    [refreshUserData]
  );

  // Bootstrap auth session + rooms + ?room= invite link
  useEffect(() => {
    let mounted = true;
    (async () => {
      try {
        let auth: { user: UserProfile; token: string };
        try {
          auth = await api.me();
        } catch {
          auth = await api.guest();
        }
        if (!mounted) return;
        setUser(auth.user);
        setToken(auth.token);
        setConfig(auth.user.config);
        void refreshUserData();
        refreshRooms();

        const params = new URLSearchParams(window.location.search);
        const inviteCode = params.get('room');
        if (inviteCode) {
          connectToRoom(inviteCode.toUpperCase(), auth.token);
        }
      } catch {
        // ignore
      }
    })();
    return () => {
      mounted = false;
      wsRef.current?.close();
    };
  }, [connectToRoom, refreshRooms, refreshUserData]);

  const aiSupportEnabled = activeRoom ? activeRoom.aiSupportEnabled : true;
  const isSeatedOnline = Boolean(
    activeRoom && !activeRoom.aiSupportEnabled && viewerSeatIndex !== null
  );

  // Execute armed Pre-Action immediately when Hero's turn arrives
  useEffect(() => {
    if (!pendingPreAction || !gameState || !legalActions) return;
    if (gameState.isHandFinished || gameState.currentActorSeatIndex !== viewerSeatIndex) return;

    const armed = pendingPreAction;
    setPendingPreAction(null);

    if (armed.kind === 'checkFold') {
      sendWs({ type: 'action', action: legalActions.canCheck ? { type: 'check' } : { type: 'fold' } });
    } else if (armed.kind === 'checkOnly' && legalActions.canCheck) {
      sendWs({ type: 'action', action: { type: 'check' } });
    } else if (armed.kind === 'callAmount' && legalActions.callAmount <= armed.amount) {
      sendWs({ type: 'action', action: legalActions.canCheck ? { type: 'check' } : { type: 'call' } });
    } else if (armed.kind === 'betOrRaise' && (legalActions.canBet || legalActions.canRaise)) {
      const clamped = Math.max(
        legalActions.minBetOrRaiseTo,
        Math.min(legalActions.maxBetOrRaiseTo, armed.amount)
      );
      sendWs({
        type: 'action',
        action: legalActions.canBet
          ? { type: 'bet', amount: clamped }
          : { type: 'raise', amount: clamped },
      });
    } else if (armed.kind === 'followAI' && aiSupportEnabled && liveAdvice) {
      sendWs({ type: 'action', action: liveAdvice.recommendedAction });
    }
  }, [pendingPreAction, gameState, legalActions, viewerSeatIndex, aiSupportEnabled, liveAdvice, sendWs]);

  // Keyboard shortcuts (exact macOS parity: F, C, R, A, G, 1-5, Space)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (workspace !== 'table' || showMultiplayer || showSettings || showAuth) return;
      const tag = (e.target as HTMLElement)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
      if (!gameState) return;

      const key = e.key.toLowerCase();
      if (key === ' ') {
        e.preventDefault();
        if (gameState.isHandFinished) {
          sendWs({ type: 'nextHand' });
        } else {
          sendWs({ type: 'fastForward' });
        }
        return;
      }

      const isTurn = !gameState.isHandFinished && gameState.currentActorSeatIndex === viewerSeatIndex && legalActions;
      if (!isTurn || !legalActions) return;

      if (key === 'f' && legalActions.canFold) {
        sendWs({ type: 'action', action: { type: 'fold' } });
      } else if (key === 'c') {
        sendWs({ type: 'action', action: legalActions.canCheck ? { type: 'check' } : { type: 'call' } });
      } else if (key === 'r' && (legalActions.canBet || legalActions.canRaise)) {
        sendWs({
          type: 'action',
          action: legalActions.canBet
            ? { type: 'bet', amount: raiseAmount }
            : { type: 'raise', amount: raiseAmount },
        });
      } else if (key === 'a' && (legalActions.canBet || legalActions.canRaise)) {
        sendWs({ type: 'action', action: { type: 'allIn' } });
      } else if (key === 'g' && aiSupportEnabled && liveAdvice) {
        sendWs({ type: 'action', action: liveAdvice.recommendedAction });
      } else if (['1', '2', '3', '4', '5'].includes(key)) {
        const presets = computeQuickBetPresets(gameState, legalActions);
        const idx = Number(key) - 1;
        if (presets[idx]) setRaiseAmount(presets[idx].amount);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [workspace, showMultiplayer, showSettings, showAuth, gameState, viewerSeatIndex, legalActions, raiseAmount, aiSupportEnabled, liveAdvice, sendWs]);

  const updateConfig = useCallback(
    (next: GameConfig, syncRoom = true) => {
      setConfig(next);
      void api.saveConfig(next).catch(() => {});
      if (syncRoom && wsRef.current?.readyState === WebSocket.OPEN) {
        sendWs({
          type: 'updateSettings',
          settings: {
            tableSize: next.tableSize,
            drillMode: next.drillMode,
            botSpeed: next.botSpeed,
            botAggression: next.botAggression,
            botThinkingMode: next.botThinkingMode,
            autoDealNextHand: next.autoDealNextHand,
            autoRebuyBots: next.autoRebuyBots,
          },
        });
      }
    },
    [sendWs]
  );

  const handleQuickPlay = async (opts: {
    tableSize: GameConfig['tableSize'];
    drillMode: DrillMode;
    botThinkingMode: GameConfig['botThinkingMode'];
    soloPractice: boolean;
  }) => {
    const nextCfg = {
      ...config,
      tableSize: opts.tableSize,
      drillMode: opts.drillMode,
      botThinkingMode: opts.botThinkingMode,
    };
    updateConfig(nextCfg, false);
    const room = await api.quickJoin(opts);
    connectToRoom(room.code, token);
  };

  const handleLaunchScenario = async (scenario: CustomTrainingScenario) => {
    if (!activeRoom || !activeRoom.aiSupportEnabled || wsRef.current?.readyState !== WebSocket.OPEN) {
      const room = await api.quickJoin({
        tableSize: config.tableSize,
        drillMode: 'standardCash',
        botThinkingMode: config.botThinkingMode,
        soloPractice: true,
      });
      connectToRoom(room.code, token);
      setTimeout(() => {
        sendWs({ type: 'launchScenario', scenario });
      }, 450);
    } else {
      sendWs({ type: 'launchScenario', scenario });
      setWorkspace('table');
    }
  };

  const localPlayer =
    gameState && viewerSeatIndex !== null
      ? gameState.players.find((p) => p.seatIndex === viewerSeatIndex)
      : null;
  const heroChips = localPlayer?.chips ?? 1000;
  const netChips = localPlayer
    ? localPlayer.chips - localPlayer.totalBuyInChips
    : stats.heroNetChips;

  return (
    <div className="flex h-screen w-screen flex-col overflow-hidden bg-[var(--casino-bg)] text-[var(--casino-text)]">
      <TopStatusBar
        workspace={workspace}
        onSelectWorkspace={(ws) => {
          if (ws === 'table' && !activeRoom && token) {
            void handleQuickPlay({
              tableSize: config.tableSize,
              drillMode: config.drillMode,
              botThinkingMode: config.botThinkingMode,
              soloPractice: false,
            });
          } else {
            setWorkspace(ws);
          }
        }}
        config={config}
        user={user}
        room={activeRoom}
        aiSupportEnabled={aiSupportEnabled}
        heroChips={heroChips}
        netChips={netChips}
        isSidebarVisible={isSidebarVisible}
        onToggleSidebar={() => setIsSidebarVisible((v) => !v)}
        onSwitchTableSize={(sz) => updateConfig({ ...config, tableSize: sz })}
        onChangeBotThinking={(m) => updateConfig({ ...config, botThinkingMode: m })}
        onChangeConcept={(c) => updateConfig({ ...config, tableConcept: c }, false)}
        onChangeDeckStyle={(d) => updateConfig({ ...config, cardDeckStyle: d }, false)}
        onToggleFourColor={() =>
          updateConfig({ ...config, fourColorDeck: !config.fourColorDeck }, false)
        }
        onToggleTheme={() =>
          updateConfig(
            { ...config, themeMode: config.themeMode === 'light' ? 'dark' : 'light' },
            false
          )
        }
        onChangeLanguage={(lang) => updateConfig({ ...config, language: lang }, false)}
        onToggleCoachMode={() =>
          updateConfig(
            {
              ...config,
              coachMode: config.coachMode === 'guidedLive' ? 'examMode' : 'guidedLive',
            },
            false
          )
        }
        onRebuy={() => sendWs({ type: 'rebuy', topUpOnly: false })}
        onOpenMultiplayer={() => setShowMultiplayer(true)}
        onOpenSettings={() => setShowSettings(true)}
        onOpenAuth={() => setShowAuth(true)}
      />

      {wsError && (
        <div className="flex items-center justify-between bg-red-600/90 px-4 py-1.5 text-[12px] font-bold text-white">
          <span>{wsError}</span>
          <button onClick={() => setWsError(null)}>✕</button>
        </div>
      )}

      {/* Active Workspace */}
      <main className="min-h-0 flex-1 overflow-hidden">
        {workspace === 'home' && (
          <HomeHub
            config={config}
            stats={stats}
            handHistory={handHistory}
            plan={plan}
            activeRoom={activeRoom}
            activeState={gameState}
            rooms={rooms}
            onQuickPlay={(opts) => void handleQuickPlay(opts)}
            onContinueTable={() => setWorkspace('table')}
            onJoinRoom={(code) => connectToRoom(code, token)}
            onOpenWorkspace={setWorkspace}
            onOpenMultiplayer={() => setShowMultiplayer(true)}
            onLaunchScenario={(sc) => void handleLaunchScenario(sc)}
          />
        )}

        {workspace === 'table' && gameState && (
          <div className="flex h-full w-full">
            <div className="flex min-w-0 flex-1 flex-col">
              {activeScenario && (
                <div
                  className="flex items-center justify-between gap-2 px-3.5 py-1.5 text-[11px]"
                  style={{
                    background: 'var(--casino-gold-soft)',
                    borderBottom: '1px solid color-mix(in srgb, var(--casino-gold) 35%, transparent)',
                  }}
                >
                  <div className="flex items-center gap-2 min-w-0">
                    <Target size={14} className="shrink-0 text-[var(--casino-gold)]" />
                    <div className="min-w-0 truncate">
                      <span className="font-bold text-[var(--casino-gold)]">
                        {activeScenario.source}: {activeScenario.title}
                      </span>{' '}
                      <span className="text-[var(--casino-text)]">— {activeScenario.coachGoal}</span>
                    </div>
                  </div>
                  <button
                    onClick={() => setActiveScenario(null)}
                    className="text-[var(--casino-text-secondary)]"
                  >
                    <X size={13} />
                  </button>
                </div>
              )}

              <div className="min-h-0 flex-1">
                <PokerTable
                  room={activeRoom}
                  state={gameState}
                  config={config}
                  viewerSeatIndex={viewerSeatIndex}
                  currentRaiserSeat={currentRaiserSeat}
                  actionSpotlight={actionSpotlight}
                  flyingChips={flyingChips}
                  onChipFlightDone={(id) =>
                    setFlyingChips((prev) => prev.filter((c) => c.id !== id))
                  }
                  botDramaBySeat={botDramaBySeat}
                  thinkingAiSeat={thinkingAiSeat}
                  turnDeadlineMs={turnDeadlineMs}
                  turnTotalMs={turnTotalMs}
                  chatMessages={chatMessages}
                  onSendChat={(text) => sendWs({ type: 'chat', text })}
                  onNextHand={() => sendWs({ type: 'nextHand' })}
                  onRebuy={() => sendWs({ type: 'rebuy', topUpOnly: false })}
                  onSitAtSeat={(seatIndex) => sendWs({ type: 'sitDown', seatIndex })}
                  pendingJoinNextHand={pendingJoinNextHand}
                />
              </div>

              <ActionBar
                state={gameState}
                config={config}
                aiSupportEnabled={aiSupportEnabled}
                viewerSeatIndex={viewerSeatIndex}
                legalActions={legalActions}
                projectedLegalActions={projectedLegalActions}
                liveAdvice={liveAdvice}
                isPreviewAdvice={isPreviewAdvice}
                examHintRevealed={examHintRevealed}
                lastDecisionGrade={lastDecisionGrade}
                raiseAmount={raiseAmount}
                onChangeRaiseAmount={setRaiseAmount}
                pendingPreAction={pendingPreAction}
                onTogglePreAction={(pa) =>
                  setPendingPreAction((cur) => (cur?.kind === pa.kind ? null : pa))
                }
                preActionRaiseAmount={preActionRaiseAmount}
                onAdjustPreActionRaise={(d) =>
                  setPreActionRaiseAmount((v) => Math.max(10, v + d))
                }
                isFastForwarding={isFastForwarding}
                autoNextHandMs={autoNextHandMs}
                hasLatestHand={handHistory.length > 0}
                onPerformAction={(action) => sendWs({ type: 'action', action })}
                onNextHand={() => sendWs({ type: 'nextHand' })}
                onRebuy={(topUpOnly) => sendWs({ type: 'rebuy', topUpOnly: Boolean(topUpOnly) })}
                onFastForward={() => sendWs({ type: 'fastForward' })}
                onOpenLatestReview={() => {
                  if (handHistory[0]) {
                    setSelectedReviewHandId(handHistory[0].id);
                    setWorkspace('review');
                  }
                }}
              />
            </div>

            {isSidebarVisible && (
              <AICoachSidebar
                state={gameState}
                config={config}
                aiSupportEnabled={aiSupportEnabled}
                stats={stats}
                handHistory={handHistory}
                viewerSeatIndex={viewerSeatIndex}
                selectedTab={sidebarTab}
                onSelectTab={setSidebarTab}
                liveAdvice={liveAdvice}
                isPreviewAdvice={isPreviewAdvice}
                examHintRevealed={examHintRevealed}
                onRevealExamHint={() => setExamHintRevealed(true)}
                onPerformAction={(action) => sendWs({ type: 'action', action })}
                onOpenSettings={() => setShowSettings(true)}
                onOpenHandReview={(handId) => {
                  setSelectedReviewHandId(handId);
                  setWorkspace('review');
                }}
                onLaunchScenario={(sc) => void handleLaunchScenario(sc)}
                llmSettings={llmSettings}
              />
            )}
          </div>
        )}

        {workspace === 'academy' && (
          <TrainingHub
            stats={stats}
            plan={plan}
            selectedLessonId={selectedLessonId}
            onSelectLesson={setSelectedLessonId}
            onMarkLessonCompleted={(lessonId) => {
              api.completeLesson(lessonId).then((st) => {
                setStats(st);
                void api.getAcademy(st).then(setPlan);
              });
            }}
            onLaunchScenario={(sc) => void handleLaunchScenario(sc)}
            onStartDrill={(mode) =>
              void handleQuickPlay({
                tableSize: config.tableSize,
                drillMode: mode,
                botThinkingMode: config.botThinkingMode,
                soloPractice: true,
              })
            }
          />
        )}

        {workspace === 'equity' &&
          (isSeatedOnline ? (
            <div className="flex h-full items-center justify-center p-6">
              <div className="max-w-[480px] space-y-4 rounded-2xl border border-amber-400/35 bg-[var(--casino-surface)] p-6 text-center shadow-2xl">
                <div className="mx-auto flex h-12 w-12 items-center justify-center rounded-full bg-amber-500/15 text-amber-300">
                  <ShieldCheck size={24} />
                </div>
                <div className="text-[17px] font-extrabold text-[var(--casino-gold)]">
                  Đang ngồi bàn Online Fair-Play
                </div>
                <p className="text-[12.5px] leading-relaxed text-[var(--casino-text-secondary)]">
                  Công cụ tính Equity &amp; AI Coach tạm khóa trong lúc bạn đang ngồi bàn Online{' '}
                  <strong className="font-mono-num text-[var(--casino-text)]">
                    #{activeRoom?.code}
                  </strong>{' '}
                  để đảm bảo công bằng tuyệt đối giữa người chơi.
                </p>
                <div className="flex flex-wrap items-center justify-center gap-2 pt-1">
                  <button
                    onClick={() => setWorkspace('table')}
                    className="rounded-xl px-4 py-2 text-[12.5px] font-extrabold text-black active:scale-95"
                    style={{ background: 'var(--casino-emerald)' }}
                  >
                    Quay lại bàn Online
                  </button>
                  <button
                    onClick={() =>
                      void handleQuickPlay({
                        tableSize: config.tableSize,
                        drillMode: config.drillMode,
                        botThinkingMode: config.botThinkingMode,
                        soloPractice: true,
                      })
                    }
                    className="rounded-xl border border-[var(--casino-gold)]/55 bg-[var(--casino-gold-soft)] px-4 py-2 text-[12.5px] font-bold text-[var(--casino-gold)] active:scale-95"
                  >
                    Mở bàn Luyện Solo (Có AI)
                  </button>
                </div>
              </div>
            </div>
          ) : (
            <EquityCalculator config={config} />
          ))}

        {workspace === 'review' && (
          <HandReview
            config={config}
            handHistory={handHistory}
            selectedHandId={selectedReviewHandId}
            onSelectHandId={setSelectedReviewHandId}
            onLaunchScenario={(sc) => void handleLaunchScenario(sc)}
            onOpenLesson={(lessonId) => {
              setSelectedLessonId(lessonId);
              setWorkspace('academy');
            }}
            onStartPlaying={() =>
              void handleQuickPlay({
                tableSize: config.tableSize,
                drillMode: config.drillMode,
                botThinkingMode: config.botThinkingMode,
                soloPractice: false,
              })
            }
          />
        )}
      </main>

      {/* Modals */}
      <MultiplayerModal
        open={showMultiplayer}
        onClose={() => setShowMultiplayer(false)}
        config={config}
        activeRoom={activeRoom}
        rooms={rooms}
        onRefreshRooms={refreshRooms}
        onJoinRoom={(code, pin, spectate) => connectToRoom(code, token, pin, spectate)}
        onRoomCreated={(room, pin) => {
          refreshRooms();
          connectToRoom(room.code, token, pin);
        }}
      />

      <SettingsModal
        open={showSettings}
        onClose={() => setShowSettings(false)}
        config={config}
        llmSettings={llmSettings}
        onSave={(cfg, llm) => {
          setLlmSettings(llm);
          updateConfig(cfg, true);
        }}
        onResetSession={() => {
          api.resetStats().then((st) => {
            setStats(st);
            setHandHistory([]);
            void api.getAcademy(st).then(setPlan);
          });
        }}
      />

      <AuthModal
        open={showAuth}
        onClose={() => setShowAuth(false)}
        user={user}
        onAuthSuccess={(u, tok) => {
          setUser(u);
          setToken(tok);
          setConfig(u.config);
          void refreshUserData();
          if (activeRoom) {
            connectToRoom(activeRoom.code, tok);
          }
        }}
      />
    </div>
  );
}

export default App;
