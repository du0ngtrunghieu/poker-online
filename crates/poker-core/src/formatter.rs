use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AITextBlockKind {
    Heading,
    Bullet,
    SubBullet,
    Paragraph,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AITextBlock {
    pub id: usize,
    pub kind: AITextBlockKind,
    pub lead_in: Option<String>,
    pub body: String,
}

pub struct AITextFormatter;

impl AITextFormatter {
    pub fn parse(raw: &str) -> Vec<AITextBlock> {
        let mut blocks = Vec::new();
        let cleaned = Self::strip_ansi(raw);

        for (idx, line_raw) in cleaned.lines().enumerate() {
            let leading_spaces = line_raw.chars().take_while(|c| *c == ' ' || *c == '\t').count();
            let trimmed = line_raw.trim();
            if trimmed.is_empty()
                || trimmed.chars().all(|c| matches!(c, '-' | '=' | '_' | '*'))
            {
                continue;
            }
            let lower = trimmed.to_lowercase();
            if lower.starts_with("dưới đây là")
                || lower.starts_with("here are")
                || lower.starts_with("here is")
            {
                continue;
            }

            let (kind, content) = if let Some(rest) = trimmed.strip_prefix("### ")
                .or_else(|| trimmed.strip_prefix("## "))
                .or_else(|| trimmed.strip_prefix("# "))
            {
                (AITextBlockKind::Heading, rest.trim())
            } else if let Some(rest) = trimmed
                .strip_prefix("- ")
                .or_else(|| trimmed.strip_prefix("* "))
                .or_else(|| trimmed.strip_prefix("• "))
            {
                if leading_spaces >= 2 {
                    (AITextBlockKind::SubBullet, rest.trim())
                } else {
                    (AITextBlockKind::Bullet, rest.trim())
                }
            } else {
                (AITextBlockKind::Paragraph, trimmed)
            };

            let plain = Self::strip_markdown(content);
            if plain.is_empty() {
                continue;
            }

            let (lead_in, body) = if let Some(colon_pos) = plain.find(':') {
                let before = plain[..colon_pos].trim();
                let after = plain[colon_pos + 1..].trim();
                if !before.is_empty() && before.chars().count() <= 64 && !after.is_empty() {
                    (Some(before.to_string()), after.to_string())
                } else {
                    (None, plain)
                }
            } else {
                (None, plain)
            };

            blocks.push(AITextBlock {
                id: idx,
                kind,
                lead_in,
                body,
            });
        }
        blocks
    }

    fn strip_ansi(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        let mut chars = s.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\x1b' && chars.peek() == Some(&'[') {
                chars.next();
                for nc in chars.by_ref() {
                    if nc.is_ascii_alphabetic() {
                        break;
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    fn strip_markdown(s: &str) -> String {
        s.replace("**", "")
            .replace("__", "")
            .replace('`', "")
            .trim()
            .to_string()
    }
}
