use crate::coach::{AICoach, LeakReport};
use crate::engine::CustomTrainingScenario;
use crate::models::{DrillMode, SessionStats, Street};
use crate::position::Position;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokerLesson {
    pub id: String,
    pub category: String,
    pub difficulty: String,
    pub estimated_minutes: u32,
    pub title: String,
    pub subtitle: String,
    pub target_leak_tags: Vec<String>,
    pub recommended_drill: DrillMode,
    pub key_takeaways: Vec<String>,
    pub table_example_vn: String,
    pub quiz_question: String,
    pub quiz_options: Vec<String>,
    pub correct_option_index: usize,
    pub quiz_explanation: String,
    pub practice_scenario: CustomTrainingScenario,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonalizedLearningPlan {
    pub headline: String,
    pub summary: String,
    pub recommended_drill: DrillMode,
    pub detected_leaks: Vec<LeakReport>,
    pub recommended_lessons: Vec<PokerLesson>,
    pub suggested_scenarios: Vec<CustomTrainingScenario>,
}

pub struct PokerAcademy;

impl PokerAcademy {
    pub fn all_lessons() -> Vec<PokerLesson> {
        vec![
            PokerLesson {
                id: "pos-rfi-fullring".into(),
                category: "Preflop".into(),
                difficulty: "Cơ bản".into(),
                estimated_minutes: 5,
                title: "Kỷ Luật Vị Trí & Open-Raise Bàn 8–10 Người".into(),
                subtitle: "Tại sao UTG chỉ mở ~12% còn BTN mở tới ~48% ở bàn Full-Ring $5/$10.".into(),
                target_leak_tags: vec!["preflop-loose".into(), "limp-passive".into()],
                recommended_drill: DrillMode::PreflopFullRing,
                key_takeaways: vec![
                    "Càng ngồi đầu bàn (UTG/UTG+1/UTG+2), càng còn nhiều đối thủ sau lưng có thể cầm AA–QQ hoặc AK.".into(),
                    "Tránh thói quen limp $10 với bài yếu như K9o, QTo, A7o ở đầu bàn — hãy Raise-or-Fold.".into(),
                    "Ở CO và BTN, bạn có lợi thế hành động sau ở mọi street nên mở rộng với suited connectors & Ax suited.".into(),
                ],
                table_example_vn: "Bàn 9 người $5/$10 (20k/BI): Cầm K♠J♠ ở BTN chưa ai mở pot → Open Raise $25 (2.5 BB) để cướp blind và chơi có vị trí khi BB call.".into(),
                quiz_question: "Bạn ngồi UTG bàn 9 người, cầm K♦T♣ (KTo), chưa ai vào pot. Lựa chọn GTO chuẩn là gì?".into(),
                quiz_options: vec![
                    "Fold — KTo quá dễ bị đè bởi AK/KQ/KJ ở bàn đông người.".into(),
                    "Limp $10 để xem Flop rẻ.".into(),
                    "Raise $30 tạo áp lực toàn bàn.".into(),
                ],
                correct_option_index: 0,
                quiz_explanation: "Chính xác! Ở UTG bàn 9-Max, KTo là hand âm EV dài hạn do dễ bị dominate (Reverse Implied Odds).".into(),
                practice_scenario: CustomTrainingScenario {
                    id: "lesson-pos-rfi".into(),
                    source: "Học Viện".into(),
                    title: "Cướp Blind Chuẩn Từ BTN Với K♠J♠".into(),
                    description: "Toàn bộ đầu và giữa bàn đã Fold tới bạn ở BTN.".into(),
                    coach_goal: "Mở pot 2.5x ($25) để gây áp lực lên SB & BB và tận dụng vị trí.".into(),
                    hero_position: Position::Btn,
                    hero_card_notations: vec!["Ks".into(), "Js".into()],
                    board_notations: vec![],
                    opponent_count: 2,
                    pot_chips: 15,
                    villain_bet_chips: 0,
                    hero_stack_chips: 1000,
                },
            },
            PokerLesson {
                id: "pot-odds-outs".into(),
                category: "Toán Học".into(),
                difficulty: "Cơ bản".into(),
                estimated_minutes: 6,
                title: "Pot Odds, Outs & Quy Tắc 2-4 Thực Chiến".into(),
                subtitle: "Tính nhanh trong 3 giây xem cú Call chờ Thùng/Sảnh có lời về dài hạn không.".into(),
                target_leak_tags: vec!["ev-loss".into()],
                recommended_drill: DrillMode::CbetSpot,
                key_takeaways: vec![
                    "Pot Odds = Tiền cần Call / (Pot hiện tại + Tiền cần Call). Đối mặt bet 1/2 pot → cần 25% equity.".into(),
                    "Quy tắc 2-4: Ở Flop nhân số outs × 4%, ở Turn nhân × 2% để ước lượng tỷ lệ ra bài chờ.".into(),
                    "Nut Flush Draw (9 outs) + Overcard ở Flop thường có 35–48% equity — Call hoặc Semi-bluff Raise đều rất mạnh.".into(),
                ],
                table_example_vn: "Pot $100, đối thủ bet $50 trên Flop K♠ 8♠ 4♦. Bạn cầm A♠ Q♠ (Nut Flush Draw + Overcard A). Cần 25% Pot Odds trong khi Equity thực ~42% → Call hoặc Raise đều +EV đậm!".into(),
                quiz_question: "Pot đang là $100, đối thủ bet $50. Bạn cần tối thiểu bao nhiêu % Equity để Call hòa vốn (chưa tính Implied Odds)?".into(),
                quiz_options: vec![
                    "50%".into(),
                    "25% (= 50 / (100 + 50 + 50))".into(),
                    "33%".into(),
                ],
                correct_option_index: 1,
                quiz_explanation: "Chuẩn xác! 50 / (100 + 50 + 50) = 50 / 200 = 25% Equity.".into(),
                practice_scenario: CustomTrainingScenario {
                    id: "lesson-pot-odds".into(),
                    source: "Học Viện".into(),
                    title: "Nut Flush Draw Đối Mặt Bet 1/2 Pot".into(),
                    description: "Flop K♠ 8♠ 4♦, đối thủ C-Bet $50 vào pot $100.".into(),
                    coach_goal: "So sánh Equity (~42%) với Pot Odds (25%) để Call hoặc Semi-bluff Raise.".into(),
                    hero_position: Position::Co,
                    hero_card_notations: vec!["As".into(), "Qs".into()],
                    board_notations: vec!["Ks".into(), "8s".into(), "4d".into()],
                    opponent_count: 1,
                    pot_chips: 100,
                    villain_bet_chips: 50,
                    hero_stack_chips: 950,
                },
            },
            PokerLesson {
                id: "cbet-board-texture".into(),
                category: "Postflop".into(),
                difficulty: "Trung cấp".into(),
                estimated_minutes: 7,
                title: "Đọc Mặt Flop (Khô vs Ướt) & Sizing C-Bet".into(),
                subtitle: "Khi nào nên C-Bet nhỏ 1/3 Pot tần suất cao, khi nào phải Bet lớn 2/3 Pot hoặc Check.".into(),
                target_leak_tags: vec!["postflop-passive".into()],
                recommended_drill: DrillMode::CbetSpot,
                key_takeaways: vec![
                    "Mặt khô cao (A♠ 7♦ 2♣): Lợi thế range tuyệt đối cho người Raise preflop → C-bet nhỏ 33% pot gần như toàn bộ range.".into(),
                    "Mặt ướt đồng chất liên kết (J♠ T♠ 8♦): Chọn lọc value mạnh & combo draw để Bet lớn 65–75% pot, bài trung bình ưu tiên Check.".into(),
                    "Đừng C-bet mù quáng vào pot 3–4 người (Multiway) khi bạn hoàn toàn trượt bài.".into(),
                ],
                table_example_vn: "Bạn mở CO với K♣Q♣, BB call. Flop A♠ 7♦ 2♣ khô ráo → C-Bet nhỏ $25 (1/3 pot $70) ép hàng loạt đôi nhỏ và bài rác của BB bỏ bài ngay.".into(),
                quiz_question: "Bạn là Preflop Aggressor ở CO, Heads-up với BB trên Flop A♠ 7♦ 2♣ (Rainbow, rất khô). Sizing C-Bet tối ưu nhất là?".into(),
                quiz_options: vec![
                    "C-Bet nhỏ 33% Pot với tần suất rất cao.".into(),
                    "Overbet 150% Pot để đuổi mọi lá bài.".into(),
                    "Luôn Check nếu không có lá Át.".into(),
                ],
                correct_option_index: 0,
                quiz_explanation: "Đúng! Trên mặt A-high rainbow cực khô, người mở pot có lợi thế range áp đảo nên sizing 33% pot đạt hiệu quả tối đa.".into(),
                practice_scenario: CustomTrainingScenario {
                    id: "lesson-cbet".into(),
                    source: "Học Viện".into(),
                    title: "C-Bet Mặt Khô A♠ 7♦ 2♣".into(),
                    description: "Bạn mở pot từ CO, BB call. Flop A♠ 7♦ 2♣, BB đã check.".into(),
                    coach_goal: "Thực hành C-Bet nhỏ ~33% pot ($25) tận dụng lợi thế range Preflop Aggressor.".into(),
                    hero_position: Position::Co,
                    hero_card_notations: vec!["Kc".into(), "Qc".into()],
                    board_notations: vec!["As".into(), "7d".into(), "2c".into()],
                    opponent_count: 1,
                    pot_chips: 70,
                    villain_bet_chips: 0,
                    hero_stack_chips: 965,
                },
            },
            PokerLesson {
                id: "facing-3bet".into(),
                category: "Preflop".into(),
                difficulty: "Trung cấp".into(),
                estimated_minutes: 6,
                title: "Ứng Biến Khi Đối Mặt 3-Bet (4-Bet / Call / Fold)".into(),
                subtitle: "Không bị mất phương hướng khi mở pot $30 rồi bị đối thủ nâng lên $90.".into(),
                target_leak_tags: vec!["preflop-loose".into(), "ev-loss".into()],
                recommended_drill: DrillMode::Facing3Bet,
                key_takeaways: vec![
                    "Với AA, KK, QQ và AK: Chủ động 4-Bet lấy value & thu hẹp SPR thay vì chỉ call thụ động ở ngoài vị trí.".into(),
                    "Call 3-Bet ưu tiên bài có khả năng chơi postflop tốt (AQs, KQs, JTs, JJ–88) khi có vị trí và stack sâu 100 BB.".into(),
                    "Mạnh dạn Fold các bài offsuit dễ bị đè (KJo, ATo, QJo) khi bị 3-Bet ở Full-Ring.".into(),
                ],
                table_example_vn: "Bạn mở CO $30 cầm A♦K♣, BTN 3-Bet lên $90. Đừng chỉ call bị động — 4-Bet lên ~$210 gây áp lực tối đa lên range 3-bet light của BTN.".into(),
                quiz_question: "Bạn mở CO $30 cầm K♦J♣ (KJo), đối thủ TAG ở BTN 3-Bet lên $95. Phương án tốt nhất là?".into(),
                quiz_options: vec![
                    "Call $65 để xem có trúng K hay J không.".into(),
                    "4-Bet bluff lên $220.".into(),
                    "Fold kỷ luật — KJo bị đè nặng bởi AK/KQ/AJ/KK/JJ.".into(),
                ],
                correct_option_index: 2,
                quiz_explanation: "Chuẩn! KJo là bẫy đốt tiền kinh điển khi call 3-bet ngoài vị trí (OOP).".into(),
                practice_scenario: CustomTrainingScenario {
                    id: "lesson-3bet".into(),
                    source: "Học Viện".into(),
                    title: "Xử Lý A♦K♣ Đối Mặt 3-Bet $90".into(),
                    description: "Đối thủ ở BTN vừa 3-Bet lên $90. Stack hiệu dụng 100 BB.".into(),
                    coach_goal: "Tự tin 4-Bet lấy value & kiểm soát quyền chủ động với AKo.".into(),
                    hero_position: Position::Co,
                    hero_card_notations: vec!["Ad".into(), "Kc".into()],
                    board_notations: vec![],
                    opponent_count: 1,
                    pot_chips: 45,
                    villain_bet_chips: 90,
                    hero_stack_chips: 970,
                },
            },
            PokerLesson {
                id: "multiway-discipline".into(),
                category: "Postflop".into(),
                difficulty: "Trung cấp".into(),
                estimated_minutes: 6,
                title: "Kỷ Luật Pot Nhiều Nhà (Multiway 3–5 Người)".into(),
                subtitle: "Tại sao Top Pair yếu không thể bắn 3 vòng ở bàn đông người — và cách tối ưu Set/Two Pair.".into(),
                target_leak_tags: vec!["ev-loss".into(), "preflop-loose".into()],
                recommended_drill: DrillMode::MultiwayPot,
                key_takeaways: vec![
                    "Khi có 4 người xem Flop, ngưỡng bài mạnh tăng vọt: Top Pair kicker trung bình chỉ là bài bắt bluff/pot control.".into(),
                    "Ngược lại, khi trúng Set (bộ ba ẩn) trên mặt có nhiều bài chờ (K♠ Q♣ 7♥), hãy Bet lớn ngay lập tức để lấy value tối đa!".into(),
                    "Giảm mạnh tần suất bluff thuần túy vì xác suất ít nhất 1 trong 3 đối thủ dính bài rất cao.".into(),
                ],
                table_example_vn: "Pot 4 nhà ($120), bạn cầm 7♣7♦ ở BTN và nổ Set trên Flop K♠ Q♣ 7♥ → Bet mạnh $80–$90 (2/3–3/4 pot) để thu phí hàng loạt Kx, Qx, JT, T9.".into(),
                quiz_question: "Pot 4 người ở Flop K♠ Q♣ 7♥, bạn cầm 7♣7♦ ở BTN và cả 3 nhà trước đều Check. Bạn nên làm gì?".into(),
                quiz_options: vec![
                    "Check slowplay cho đối thủ hit thêm.".into(),
                    "Bet lớn 65–75% Pot ngay để lấy value từ Kx/Qx và thu phí sảnh JT/AJ/T9.".into(),
                    "Bet nhỏ 15% Pot để giữ tất cả ở lại.".into(),
                ],
                correct_option_index: 1,
                quiz_explanation: "Đúng! Mặt K-Q-7 có rất nhiều bài sẵn sàng call lớn; slowplay sẽ làm mất cực nhiều EV và cho đối thủ lật sảnh miễn phí.".into(),
                practice_scenario: CustomTrainingScenario {
                    id: "lesson-multiway".into(),
                    source: "Học Viện".into(),
                    title: "Khai Thác Set 7♣7♦ Trong Pot 4 Nhà".into(),
                    description: "Flop K♠ Q♣ 7♥ với 3 đối thủ đã Check tới bạn ở BTN.".into(),
                    coach_goal: "Bet mạnh 65–75% pot ($80–$90) lấy value dày, không slowplay trên mặt nhiều draw.".into(),
                    hero_position: Position::Btn,
                    hero_card_notations: vec!["7c".into(), "7d".into()],
                    board_notations: vec!["Ks".into(), "Qc".into(), "7h".into()],
                    opponent_count: 3,
                    pot_chips: 120,
                    villain_bet_chips: 0,
                    hero_stack_chips: 970,
                },
            },
            PokerLesson {
                id: "bluff-blockers".into(),
                category: "Tấn Công".into(),
                difficulty: "Nâng cao".into(),
                estimated_minutes: 8,
                title: "Bluff River Có Blocker (Nut Flush Blocker)".into(),
                subtitle: "Nghệ thuật chọn đúng lá bài cầm Át đồng chất để đại diện Thùng Chúa ở River.".into(),
                target_leak_tags: vec!["postflop-passive".into()],
                recommended_drill: DrillMode::CbetSpot,
                key_takeaways: vec![
                    "Cầm A♠ trên mặt 3 lá bích (K♣ 9♠ 5♠ 2♦ Q♠) chặn đứng Nut Flush của đối thủ — họ gần như không thể cầm bài mạnh nhất.".into(),
                    "Bluff hiệu quả nhất trước đối thủ biết suy nghĩ (TAG/Shark/Nit), tránh bluff trước Calling Station.".into(),
                    "Sử dụng sizing lớn (75–120% pot) ở River để tạo áp lực thật sự lên Top Pair / Two Pair của đối thủ.".into(),
                ],
                table_example_vn: "River ra lá Q♠ hoàn thành 3 bích trên mặt K♣ 9♠ 5♠ 2♦ Q♠. Bạn trượt sảnh với A♠J♥ nhưng cầm đúng A♠ chặn Thùng Chúa → Bluff lớn ~80–100% pot khi đối thủ check!".into(),
                quiz_question: "Tại sao A♠J♥ là ứng viên bluff River xuất sắc hơn 8♥7♥ trên mặt K♣ 9♠ 5♠ 2♦ Q♠?".into(),
                quiz_options: vec![
                    "Vì A♠ chặn tổ hợp Thùng Chúa (Nut Flush) trong range call của đối thủ.".into(),
                    "Vì bài có lá Át luôn thắng showdown.".into(),
                    "Không có sự khác biệt giữa hai bài.".into(),
                ],
                correct_option_index: 0,
                quiz_explanation: "Xuất sắc! Hiệu ứng Card Removal (Blocker) giúp giảm đáng kể tần suất đối thủ có bài đủ mạnh để call.".into(),
                practice_scenario: CustomTrainingScenario {
                    id: "lesson-blocker".into(),
                    source: "Học Viện".into(),
                    title: "Bluff River Với Nut Flush Blocker A♠".into(),
                    description: "River Q♠ tạo mặt 3 bích. Đối thủ đã Check. Bạn cầm A♠J♥.".into(),
                    coach_goal: "Tận dụng lá A♠ chặn Thùng Chúa để thực hiện cú bluff sizing lớn ở River.".into(),
                    hero_position: Position::Co,
                    hero_card_notations: vec!["As".into(), "Jh".into()],
                    board_notations: vec!["Kc".into(), "9s".into(), "5s".into(), "2d".into(), "Qs".into()],
                    opponent_count: 1,
                    pot_chips: 220,
                    villain_bet_chips: 0,
                    hero_stack_chips: 780,
                },
            },
            PokerLesson {
                id: "short-stack-push-fold".into(),
                category: "Sizing".into(),
                difficulty: "Trung cấp".into(),
                estimated_minutes: 5,
                title: "Chiến Thuật Short-Stack (15–30 BB) & Resteal Shove".into(),
                subtitle: "Tối đa hóa Fold Equity khi stack còn 20–25 BB ($200–$250) bằng cú 3-Bet All-in.".into(),
                target_leak_tags: vec!["preflop-nit".into(), "ev-loss".into()],
                recommended_drill: DrillMode::ShortStack,
                key_takeaways: vec![
                    "Ở mức 20–25 BB, 3-Bet nhỏ rồi phải bỏ bài trước 4-Bet là đốt tiền nặng — hãy chọn 3-Bet Jam (All-in) để lấy toàn bộ Fold Equity.".into(),
                    "Pocket Pairs trung bình (77–TT), AQ, AJ, KQs cực mạnh để Resteal All-in từ BB/SB trước BTN/CO mở rộng.".into(),
                    "Khi còn <= 14 BB chưa ai mở, áp dụng chiến thuật Push-or-Fold gọn gàng.".into(),
                ],
                table_example_vn: "Stack bạn còn $220 (22 BB) ở BB, cầm 9♣9♦. BTN mở $25 → 3-Bet All-in $220 ép toàn bộ bài rác của BTN fold và thắng pot miễn phí hoặc flip đẹp.".into(),
                quiz_question: "Bạn còn 22 BB ($220) ở BB cầm 9♣9♦, BTN mở $25. Hành động tối ưu nhất là?".into(),
                quiz_options: vec![
                    "Fold chờ AA/KK.".into(),
                    "3-Bet All-in ($220) để tận dụng Fold Equity & Equity mạnh của 99.".into(),
                    "Raise nhỏ lên $55 để thăm dò.".into(),
                ],
                correct_option_index: 1,
                quiz_explanation: "Chuẩn GTO! Ở 22 BB, 99 có equity áp đảo trước range mở rộng của BTN và Resteal Jam mang lại EV vượt trội.".into(),
                practice_scenario: CustomTrainingScenario {
                    id: "lesson-shortstack".into(),
                    source: "Học Viện".into(),
                    title: "Resteal All-in 22 BB Từ BB Với 9♣9♦".into(),
                    description: "BTN mở $25. Bạn ngồi BB với stack ngắn $220 cầm 9♣9♦.".into(),
                    coach_goal: "Đẩy 3-Bet Jam (All-in) tối đa hóa Fold Equity ở stack ngắn.".into(),
                    hero_position: Position::Bb,
                    hero_card_notations: vec!["9c".into(), "9d".into()],
                    board_notations: vec![],
                    opponent_count: 1,
                    pot_chips: 15,
                    villain_bet_chips: 25,
                    hero_stack_chips: 220,
                },
            },
        ]
    }

    pub fn build_learning_plan(stats: &SessionStats) -> PersonalizedLearningPlan {
        let leaks = AICoach::detect_leaks(&stats.hero_hud, &stats.decision_grades);
        let leak_tags: Vec<String> = leaks.iter().map(|l| l.tag.clone()).collect();

        let mut loss_by_street: HashMap<Street, f64> = HashMap::new();
        for g in &stats.decision_grades {
            *loss_by_street.entry(g.street).or_insert(0.0) += g.ev_loss_bb;
        }
        let weakest_street = loss_by_street
            .into_iter()
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(s, _)| s);

        let mut lessons = Self::all_lessons();
        lessons.sort_by(|a, b| {
            let sa = Self::relevance_score(a, stats, &leak_tags, weakest_street);
            let sb = Self::relevance_score(b, stats, &leak_tags, weakest_street);
            sb.cmp(&sa)
        });

        let recommended_drill = lessons
            .first()
            .map(|l| l.recommended_drill)
            .unwrap_or(DrillMode::PreflopFullRing);
        let suggested_scenarios = lessons
            .iter()
            .take(4)
            .map(|l| l.practice_scenario.clone())
            .collect();

        let headline = if stats.total_hands < 5 {
            "Lộ Trình Khởi Động Full-Ring $5/$10 (8–10 Người)".into()
        } else if let Some(first_high) = leaks.iter().find(|l| l.severity == crate::coach::LeakSeverity::High) {
            format!("Trọng Tâm Cần Sửa: {}", first_high.title)
        } else {
            format!(
                "Phong Độ Ổn Định ({:.0}% Chuẩn AI) — Nâng Trình Chiến Thuật",
                stats.optimal_or_good_rate_pct()
            )
        };

        let summary = if let Some(ws) = weakest_street {
            format!(
                "Hệ thống phát hiện vòng {} là nơi bạn mất EV nhiều nhất. Ưu tiên luyện các bài học và thế bài thực hành được xếp trên cùng.",
                ws.short_name()
            )
        } else {
            "Bắt đầu từ kỷ luật vị trí Preflop, Pot Odds và C-Bet mặt khô để xây dựng nền tảng thắng ổn định.".into()
        };

        PersonalizedLearningPlan {
            headline,
            summary,
            recommended_drill,
            detected_leaks: leaks,
            recommended_lessons: lessons,
            suggested_scenarios,
        }
    }

    fn relevance_score(
        lesson: &PokerLesson,
        stats: &SessionStats,
        leak_tags: &[String],
        weakest_street: Option<Street>,
    ) -> i32 {
        let mut s = 0i32;
        if !stats.completed_lesson_ids.contains(&lesson.id) {
            s += 25;
        }
        for tag in &lesson.target_leak_tags {
            if leak_tags.contains(tag) {
                s += 30;
            }
        }
        if let Some(ws) = weakest_street {
            if (ws == Street::Preflop && lesson.category == "Preflop")
                || (ws != Street::Preflop && lesson.category == "Postflop")
            {
                s += 35;
            }
        }
        if lesson.id == "pos-rfi-fullring"
            && stats.hero_hud.hands_played >= 10
            && stats.hero_hud.vpip_pct() > 30.0
        {
            s += 40;
        }
        s
    }
}
