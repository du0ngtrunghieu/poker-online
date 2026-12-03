use crate::engine::CustomTrainingScenario;
use crate::models::{ActionEvent, DecisionGrade, GradeRating, HandRecord, PlayerAction, Street};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HandTimelineItem {
    pub id: Uuid,
    pub event: ActionEvent,
    pub matched_grade: Option<DecisionGrade>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HandReviewReport {
    pub record: HandRecord,
    pub overall_score: u32,
    pub headline: String,
    pub good_highlights: Vec<String>,
    pub mistakes_to_fix: Vec<String>,
    pub action_timeline: Vec<HandTimelineItem>,
    pub suggested_lesson_id: String,
    pub replay_scenario: CustomTrainingScenario,
}

pub struct HandReviewer;

impl HandReviewer {
    pub fn review(record: &HandRecord) -> HandReviewReport {
        let overall_score = if record.hero_grades.is_empty() {
            if record.hero_net_chips >= 0 { 85 } else { 68 }
        } else {
            let total_loss: f64 = record.hero_grades.iter().map(|g| g.ev_loss_bb).sum();
            let penalty = (total_loss * 9.0).round().min(75.0) as u32;
            100u32.saturating_sub(penalty).max(20)
        };

        let headline = if overall_score >= 90 {
            format!("Ván #{} — Chơi rất chuẩn GTO ({}/100)", record.hand_number, overall_score)
        } else if overall_score >= 72 {
            format!("Ván #{} — Khá tốt, còn điểm tối ưu ({}/100)", record.hand_number, overall_score)
        } else {
            format!("Ván #{} — Cần rút kinh nghiệm EV ({}/100)", record.hand_number, overall_score)
        };

        let mut good_highlights = Vec::new();
        let mut mistakes_to_fix = Vec::new();
        for g in &record.hero_grades {
            if matches!(g.rating, GradeRating::Optimal | GradeRating::Good) {
                good_highlights.push(format!("[{}] {}", g.street.short_name(), g.feedback_vietnamese));
            } else {
                mistakes_to_fix.push(format!("[{}] {}", g.street.short_name(), g.feedback_vietnamese));
            }
        }
        if good_highlights.is_empty() {
            good_highlights.push("Bạn đã hoàn thành ván đấu và lưu log chi tiết để rút kinh nghiệm.".into());
        }
        if mistakes_to_fix.is_empty() {
            mistakes_to_fix.push("Không có lỗi EV đáng kể nào trong ván này — tiếp tục giữ kỷ luật!".into());
        }

        // Pair action timeline with hero grades
        let mut grade_idx = 0usize;
        let mut timeline = Vec::with_capacity(record.action_log.len());
        for evt in &record.action_log {
            let matched = if evt.is_hero && grade_idx < record.hero_grades.len() {
                let g = &record.hero_grades[grade_idx];
                if g.street == evt.street {
                    grade_idx += 1;
                    Some(g.clone())
                } else {
                    None
                }
            } else {
                None
            };
            timeline.push(HandTimelineItem {
                id: evt.id,
                event: evt.clone(),
                matched_grade: matched,
            });
        }

        let worst = record
            .hero_grades
            .iter()
            .max_by(|a, b| a.ev_loss_bb.partial_cmp(&b.ev_loss_bb).unwrap_or(std::cmp::Ordering::Equal));

        let (mistake_street, suggested_lesson_id) = match worst {
            Some(w) => {
                let lesson = match (w.street, w.chosen_action) {
                    (Street::Preflop, PlayerAction::Call) => "facing-3bet",
                    (Street::Preflop, _) => "pos-rfi-fullring",
                    (Street::Flop, _) => "cbet-board-texture",
                    (Street::Turn, _) => "pot-odds-outs",
                    (Street::River, _) => "bluff-blockers",
                };
                (w.street, lesson.to_string())
            }
            None => (Street::Flop, "pos-rfi-fullring".to_string()),
        };

        let slice_len = match mistake_street {
            Street::Preflop => 0,
            Street::Flop => 3.min(record.community_cards.len()),
            Street::Turn => 4.min(record.community_cards.len()),
            Street::River => 5.min(record.community_cards.len()),
        };
        let board_notations: Vec<String> = record
            .community_cards
            .iter()
            .take(slice_len)
            .map(|c| c.notation())
            .collect();
        let hero_notations: Vec<String> = if record.hero_cards.len() == 2 {
            record.hero_cards.iter().map(|c| c.notation()).collect()
        } else {
            vec!["As".into(), "Kd".into()]
        };

        let replay_scenario = CustomTrainingScenario {
            id: format!("replay-{}", record.hand_number),
            source: "Hand Review".into(),
            title: format!("Đánh lại Ván #{} ({})", record.hand_number, mistake_street.short_name()),
            description: format!(
                "Tái hiện tình huống ở {} với bài {} vị trí {}.",
                mistake_street.short_name(),
                hero_notations.join(" "),
                record.hero_position.short_name()
            ),
            coach_goal: worst
                .map(|w| w.feedback_vietnamese.clone())
                .unwrap_or_else(|| "Thực hành lại lựa chọn EV tối ưu trên bàn.".into()),
            hero_position: record.hero_position,
            hero_card_notations: hero_notations,
            board_notations,
            opponent_count: 2,
            pot_chips: (record.total_pot_chips / 2).clamp(30, 600),
            villain_bet_chips: if mistake_street == Street::Preflop { 30 } else { 40 },
            hero_stack_chips: 1000,
        };

        HandReviewReport {
            record: record.clone(),
            overall_score,
            headline,
            good_highlights,
            mistakes_to_fix,
            action_timeline: timeline,
            suggested_lesson_id,
            replay_scenario,
        }
    }
}
