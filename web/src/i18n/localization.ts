import type { AppLanguage, PlayerAction } from '../types/poker';

export const PokerCurrency = {
  smallBlind: 5,
  bigBlind: 10,
  buyInChips: 1000,
  buyInVnd: 20000,
  vndPerChip: 20,

  chipsToVnd(chips: number): number {
    return chips * 20;
  },

  chipsToBb(chips: number): number {
    return chips / 10;
  },

  chipsToBuyIns(chips: number): number {
    return chips / 1000;
  },

  formatChips(chips: number, signed = false): string {
    const abs = Math.abs(Math.round(chips)).toLocaleString('en-US');
    if (chips < 0) return `-$${abs}`;
    return signed && chips > 0 ? `+$${abs}` : `$${abs}`;
  },

  formatBuyIns(chips: number, signed = false): string {
    const bi = chips / 1000;
    const prefix = bi < -0.004 ? '-' : signed && bi > 0.004 ? '+' : '';
    const fixed = Math.abs(bi).toFixed(2).replace(/\.00$/, '').replace(/(\.\d)0$/, '$1');
    return `${prefix}${fixed} BI`;
  },

  formatChipsAndBuyIns(chips: number, signed = false): string {
    return `${this.formatChips(chips, signed)} · ${this.formatBuyIns(chips, signed)}`;
  },

  formatVnd(vnd: number, compact = true, signed = false): string {
    const abs = Math.abs(Math.round(vnd));
    const prefix = vnd < 0 ? '-' : signed && vnd > 0 ? '+' : '';
    if (!compact) return `${prefix}${abs.toLocaleString('en-US')}₫`;
    if (abs < 1000) return `${prefix}${abs}₫`;
    const k = abs / 1000;
    if (abs % 1000 === 0) return `${prefix}${Math.round(k)}k`;
    if ((abs * 10) % 1000 === 0) return `${prefix}${k.toFixed(1)}k`;
    return `${prefix}${k.toFixed(2)}k`;
  },

  formatDual(chips: number, signed = false): string {
    return `${this.formatChips(chips, signed)} (${this.formatVnd(chips * 20, true, signed)})`;
  },

  formatBb(chips: number, signed = false): string {
    return this.formatBbValue(chips / 10, signed);
  },

  formatBbValue(bb: number, signed = false): string {
    const abs = Math.abs(bb);
    const prefix = bb < -0.005 ? '-' : signed && bb > 0.005 ? '+' : '';
    const rounded = Math.round(abs);
    if (Math.abs(abs - rounded) < 0.05) return `${prefix}${rounded} BB`;
    return `${prefix}${abs.toFixed(1)} BB`;
  },
};

export function actionShortLabel(action: PlayerAction, callAmount = 0): string {
  switch (action.type) {
    case 'fold': return 'Fold';
    case 'check': return 'Check';
    case 'call': return callAmount > 0 ? `Call $${callAmount}` : 'Call';
    case 'bet': return `Bet $${action.amount}`;
    case 'raise': return `Raise $${action.amount}`;
    case 'allIn': return 'All-in';
  }
}

export interface L10nStrings {
  appTitle: string;
  stakesSummary: string;
  playersCount: (n: number) => string;
  currentStack: string;
  sessionNet: string;
  coachGuidedShort: string;
  coachExamShort: string;
  settingsTitle: string;
  tabCoach: string;
  tabRange: string;
  tabHistory: string;
  tabLedger: string;
  handLabel: (n: number) => string;
  handFinished: string;
  topUpLabel: string;
  nextHandButton: string;
  rebuyButton: string;
  fastForwardButton: string;
  preActionCheckFold: string;
  preActionCheck: string;
  preActionCall: (amt: number) => string;
  waitingPrefix: string;
  runningOutCards: string;
  followAIButton: string;
  foldActionTitle: string;
  foldSubtitle: string;
  checkActionTitle: string;
  callActionTitle: string;
  betRaiseLabel: (isAllIn: boolean, isBet: boolean) => string;
  chooseSizingLabel: (isBet: boolean) => string;
  coachStep1Title: string;
  coachStep2Title: string;
  coachStep3Title: string;
  coachStep4Title: string;
  coachStep5EVTitle: string;
  chatPlaceholder: string;
  askGeminiNow: string;
  reanalyzeGemini: string;
  noHandHistoryTitle: string;
  leakFinderHeader: string;
  multiplayerButtonTitle: string;
}

export function getL10n(lang: AppLanguage): L10nStrings {
  return {
    appTitle: { vi: 'Poker Trainer VN', en: 'Poker Trainer Pro', ja: 'Poker Trainer JP', zh: 'Poker Trainer 德扑训练' }[lang],
    stakesSummary: {
      vi: 'SB $5 / BB $10 · 1 Buy-in = $1,000 = 20k',
      en: 'SB $5 / BB $10 · 1 Buy-in = $1,000 (20k VND)',
      ja: 'SB $5 / BB $10 · 1バイイン = $1,000 (20k)',
      zh: 'SB $5 / BB $10 · 1手买入 = $1,000 (20k)',
    }[lang],
    playersCount: (n) => ({ vi: `${n} người`, en: `${n}-Max`, ja: `${n}人`, zh: `${n}人桌` }[lang]),
    currentStack: { vi: 'Stack hiện tại', en: 'Current Stack', ja: '現在スタック', zh: '当前筹码' }[lang],
    sessionNet: { vi: 'Lời/Lỗ phiên', en: 'Session Net', ja: 'セッション収支', zh: '本场盈亏' }[lang],
    coachGuidedShort: { vi: 'AI Hướng dẫn', en: 'Guided AI', ja: 'AIガイド', zh: 'AI 指导' }[lang],
    coachExamShort: { vi: 'Thi đấu', en: 'Exam', ja: 'テスト', zh: '实战考评' }[lang],
    settingsTitle: { vi: 'Cài Đặt Bàn Tập & AI Coach', en: 'Table & AI Coach Settings', ja: 'テーブル＆AIコーチ設定', zh: '牌桌与 AI 教练设置' }[lang],
    tabCoach: { vi: 'Trợ Lý AI', en: 'AI Coach', ja: 'AIコーチ', zh: 'AI 教练' }[lang],
    tabRange: { vi: 'Range 13×13', en: '13×13 Range', ja: 'レンジ表', zh: '范围表' }[lang],
    tabHistory: { vi: 'Lịch Sử', en: 'History', ja: '履歴', zh: '牌局记录' }[lang],
    tabLedger: { vi: 'Sổ Tiền', en: 'Ledger', ja: '収支表', zh: '账本' }[lang],
    handLabel: (n) => ({ vi: `Ván #${n}`, en: `Hand #${n}`, ja: `ハンド #${n}`, zh: `第 ${n} 手` }[lang]),
    handFinished: { vi: 'đã kết thúc', en: 'completed', ja: '終了', zh: '已结束' }[lang],
    topUpLabel: { vi: 'Nạp đủ $1,000 (20k)', en: 'Top Up $1,000 (20k)', ja: '$1,000へ補充', zh: '补满 $1,000' }[lang],
    nextHandButton: { vi: 'Ván tiếp theo', en: 'Next Hand', ja: '次のハンド', zh: '下一手' }[lang],
    rebuyButton: { vi: 'Rebuy +$1,000 (+20k) [Space]', en: 'Rebuy +$1,000 [Space]', ja: 'リバイ +$1,000', zh: '重购 +$1,000' }[lang],
    fastForwardButton: { vi: 'Tua nhanh ván này [Space]', en: 'Fast-Forward Hand [Space]', ja: '早送り [Space]', zh: '快进本局 [Space]' }[lang],
    preActionCheckFold: { vi: 'Tự động Check/Fold', en: 'Auto Check/Fold', ja: '自動Check/Fold', zh: '自动过/弃' }[lang],
    preActionCheck: { vi: 'Tự động Check', en: 'Auto Check', ja: '自動チェック', zh: '自动过牌' }[lang],
    preActionCall: (amt) => ({ vi: `Tự động Call $${amt}`, en: `Auto Call $${amt}`, ja: `自動コール $${amt}`, zh: `自动跟注 $${amt}` }[lang]),
    waitingPrefix: { vi: 'Lượt của', en: 'Acting:', ja: 'アクション中:', zh: '思考中:' }[lang],
    runningOutCards: { vi: 'Đang lật các lá bài chung...', en: 'Dealing remaining board...', ja: 'ボード展開中...', zh: '正在发公共牌...' }[lang],
    followAIButton: { vi: 'Làm theo AI [G]', en: 'Follow AI [G]', ja: 'AI推奨 [G]', zh: '跟随 AI [G]' }[lang],
    foldActionTitle: 'Fold [F]',
    foldSubtitle: { vi: 'Bỏ bài', en: 'Give up', ja: '降りる', zh: '弃牌' }[lang],
    checkActionTitle: 'Check [C]',
    callActionTitle: 'Call [C]',
    betRaiseLabel: (isAllIn, isBet) => (isAllIn ? 'All-in [R]' : isBet ? 'Bet [R]' : 'Raise [R]'),
    chooseSizingLabel: (isBet) => ({
      vi: `Mức ${isBet ? 'Bet' : 'Raise'}:`,
      en: `${isBet ? 'Bet' : 'Raise'} Size:`,
      ja: `${isBet ? 'ベット' : 'レイズ'}額:`,
      zh: `${isBet ? '下注' : '加注'}尺度:`,
    }[lang]),
    coachStep1Title: { vi: 'Vị trí & Bối cảnh bàn', en: 'Position & Table Context', ja: 'ポジション＆状況', zh: '位置与牌桌背景' }[lang],
    coachStep2Title: { vi: 'Bài của bạn & Mặt Flop/Board', en: 'Hand Strength & Board Texture', ja: 'ハンド＆ボード', zh: '手牌与公共牌面' }[lang],
    coachStep3Title: { vi: 'Toán học: Equity, Pot Odds & Implied Odds', en: 'Math: Equity, Pot Odds & Implied Odds', ja: '確率: エクイティ', zh: '数学: 胜率与赔率' }[lang],
    coachStep4Title: { vi: 'Đọc đối thủ & Khai thác', en: 'Opponent Reads & Exploits', ja: '相手レンジ分析', zh: '对手范围分析' }[lang],
    coachStep5EVTitle: { vi: '5. So sánh EV các lựa chọn (BB & Chip)', en: '5. EV Comparison (BB & Chips)', ja: '5. EV比較', zh: '5. EV 对比' }[lang],
    chatPlaceholder: { vi: 'Hỏi AI Coach về ván này...', en: 'Ask AI Coach about this spot...', ja: 'AIコーチに質問...', zh: '向 AI 教练提问...' }[lang],
    askGeminiNow: { vi: 'Hỏi AI ngay', en: 'Ask AI', ja: 'AIに聞く', zh: '立即问 AI' }[lang],
    reanalyzeGemini: { vi: 'Phân tích lại', en: 'Re-analyze', ja: '再分析', zh: '重新分析' }[lang],
    noHandHistoryTitle: { vi: 'Chưa có ván nào hoàn tất', en: 'No Completed Hands Yet', ja: '履歴なし', zh: '暂无牌局记录' }[lang],
    leakFinderHeader: { vi: 'Phát hiện điểm yếu (Leak Finder)', en: 'Leak Finder & Diagnostics', ja: 'リーク診断', zh: '漏洞诊断' }[lang],
    multiplayerButtonTitle: { vi: 'Nhiều người', en: 'Multiplayer', ja: 'マルチ', zh: '多人模式' }[lang],
  };
}
