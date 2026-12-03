import React, { useEffect, useMemo, useState } from 'react';
import type { AITextBlock } from '../types/poker';

/** Clean Markdown-free parser matching `AITextFormatter.swift` */
export function parseAITextBlocks(raw: string): AITextBlock[] {
  const blocks: AITextBlock[] = [];
  const lines = raw.split('\n');
  lines.forEach((lineRaw, idx) => {
    const leading = lineRaw.length - lineRaw.trimStart().length;
    const trimmed = lineRaw.trim();
    if (!trimmed || /^[-=_*]+$/.test(trimmed)) return;
    const lower = trimmed.toLowerCase();
    if (
      lower.startsWith('dưới đây là') ||
      lower.startsWith('here are') ||
      lower.startsWith('here is')
    ) {
      return;
    }

    let kind: AITextBlock['kind'] = 'paragraph';
    let content = trimmed;
    if (/^#{1,3}\s+/.test(trimmed)) {
      kind = 'heading';
      content = trimmed.replace(/^#{1,3}\s+/, '').trim();
    } else if (/^[-*•]\s+/.test(trimmed)) {
      kind = leading >= 2 ? 'subBullet' : 'bullet';
      content = trimmed.replace(/^[-*•]\s+/, '').trim();
    }

    const plain = content.replace(/\*\*/g, '').replace(/__/g, '').replace(/`/g, '').trim();
    if (!plain) return;

    const colon = plain.indexOf(':');
    let leadIn: string | null = null;
    let body = plain;
    if (colon > 0 && colon <= 64 && colon < plain.length - 1) {
      leadIn = plain.slice(0, colon).trim();
      body = plain.slice(colon + 1).trim();
    }
    blocks.push({ id: idx, kind, leadIn, body });
  });
  return blocks;
}

/** Word-by-word streaming text renderer ported 1:1 from `StreamingAITextView.swift` */
export const StreamingAIText: React.FC<{
  fullText: string;
  isGenerating?: boolean;
  animate?: boolean;
  fontSize?: number;
}> = ({ fullText, isGenerating = false, animate = true, fontSize = 11.5 }) => {
  const words = useMemo(() => fullText.split(/(\s+)/), [fullText]);
  const [shown, setShown] = useState(animate ? 0 : words.length);
  const [caretOn, setCaretOn] = useState(true);

  useEffect(() => {
    if (!animate) {
      setShown(words.length);
      return;
    }
    setShown(0);
    let current = 0;
    let tick = 0;
    const id = setInterval(() => {
      tick++;
      const rem = words.length - current;
      const step = Math.max(3, rem > 36 ? Math.floor(rem / 14) : 3);
      current = Math.min(words.length, current + step);
      setShown(current);
      if (tick % 8 === 0) setCaretOn((c) => !c);
      if (current >= words.length && !isGenerating) {
        clearInterval(id);
      }
    }, 18);
    return () => clearInterval(id);
  }, [fullText, animate, isGenerating, words.length]);

  const displayed = animate ? words.slice(0, shown).join('') : fullText;
  const blocks = useMemo(() => parseAITextBlocks(displayed), [displayed]);
  const activeCaret = isGenerating || (animate && shown < words.length);

  if (blocks.length === 0 && isGenerating) {
    return (
      <div className="flex items-center gap-1 text-[var(--casino-text-secondary)]" style={{ fontSize }}>
        <span>Đang phân tích</span>
        <span className="font-bold text-[var(--casino-gold)]">{caretOn ? '▍' : ''}</span>
      </div>
    );
  }

  return (
    <div className="flex flex-col gap-1.5" style={{ fontSize }}>
      {blocks.map((block, i) => {
        const showCaret = activeCaret && caretOn && i === blocks.length - 1;
        if (block.kind === 'heading') {
          return (
            <div key={block.id} className="pt-0.5 font-bold text-[var(--casino-gold)]">
              {block.leadIn ? `${block.leadIn}: ` : ''}
              {block.body}
              {showCaret && <span className="text-[var(--casino-gold)]"> ▍</span>}
            </div>
          );
        }
        if (block.kind === 'bullet' || block.kind === 'subBullet') {
          return (
            <div
              key={block.id}
              className={`flex items-start gap-1.5 ${block.kind === 'subBullet' ? 'pl-3 text-[var(--casino-text-secondary)]' : 'text-[var(--casino-text)]'}`}
            >
              <span
                className="mt-1.5 shrink-0 rounded-full"
                style={{
                  width: block.kind === 'bullet' ? 4.5 : 3.5,
                  height: block.kind === 'bullet' ? 4.5 : 3.5,
                  background:
                    block.kind === 'bullet'
                      ? 'var(--casino-gold)'
                      : 'var(--casino-text-muted)',
                }}
              />
              <span className="leading-relaxed">
                {block.leadIn && <strong className="font-bold">{block.leadIn}: </strong>}
                {block.body}
                {showCaret && <span className="font-bold text-[var(--casino-gold)]"> ▍</span>}
              </span>
            </div>
          );
        }
        return (
          <div key={block.id} className="leading-relaxed text-[var(--casino-text)]">
            {block.leadIn && <strong className="font-bold">{block.leadIn}: </strong>}
            {block.body}
            {showCaret && <span className="font-bold text-[var(--casino-gold)]"> ▍</span>}
          </div>
        );
      })}
    </div>
  );
};
