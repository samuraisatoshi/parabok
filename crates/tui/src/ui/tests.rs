use std::collections::BTreeMap;

use parabok_app::{BeatenBy, CloudPoint, CompareReport, FrontierRow, MetricGap, WhyReport};
use parabok_domain::{Direction, EdgeKind, Hash, MetricSpec, ScoreRelation, TreeDiff};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;

use super::draw;
use super::theme;
use crate::model::{Model, Screen};

fn hash(byte: char) -> Hash {
    Hash::parse(&byte.to_string().repeat(64)).unwrap()
}

fn buffer(model: &Model) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(160, 44)).unwrap();
    terminal.draw(|frame| draw(frame, model)).unwrap();
    terminal.backend().buffer().clone()
}

fn painted(model: &Model) -> String {
    let buffer = buffer(model);
    let mut text = String::new();
    for y in 0..buffer.area.height {
        for x in 0..buffer.area.width {
            text.push_str(buffer[(x, y)].symbol());
        }
        text.push('\n');
    }
    text
}

fn why(claim: &str) -> WhyReport {
    WhyReport {
        variant: hash('a'),
        campaign: "evolucao".into(),
        edge: EdgeKind::Seed,
        claim: claim.into(),
        assumptions: Vec::new(),
        intent: String::new(),
        agent: "researcher".into(),
        parents: Vec::new(),
        children: vec![hash('b')],
        child_claims: vec!["sessão gravada".into()],
        trials: Vec::new(),
        rejection: None,
        on_frontier: false,
        beaten_by: Vec::new(),
        parent_claims: Vec::new(),
        promotions: Vec::new(),
        refs: Vec::new(),
    }
}

fn scored(byte: char, status: &'static str, tests: f64, latency: f64) -> CloudPoint {
    CloudPoint {
        variant: hash(byte),
        claim: format!("claim {byte}"),
        status,
        metrics: Some(BTreeMap::from([
            ("latency_ms".to_string(), latency),
            ("tests".to_string(), tests),
        ])),
    }
}

fn campaign() -> Model {
    let mut model = Model::empty();
    model.campaigns = vec!["search".into()];
    model.schema = vec![
        MetricSpec { name: "tests".into(), direction: Direction::Higher },
        MetricSpec { name: "latency_ms".into(), direction: Direction::Lower },
    ];
    model.cloud = vec![
        scored('a', parabok_domain::ON_FRONTIER, 10.0, 50.0),
        scored('b', parabok_domain::ON_FRONTIER, 8.0, 20.0),
        scored('c', parabok_domain::SUPERSEDED, 6.0, 60.0),
        scored('d', parabok_domain::REJECTED, 2.0, 90.0),
        CloudPoint { variant: hash('e'), claim: "e".into(), status: parabok_domain::UNMEASURED, metrics: None },
    ];
    model.frontier = model.cloud[..2]
        .iter()
        .map(|point| FrontierRow {
            variant: point.variant,
            claim: point.claim.clone(),
            metrics: point.metrics.clone().unwrap(),
        })
        .collect();
    model.screen = Screen::Frontier;
    model
}

#[test]
fn lineage_and_compare_name_the_premise() {
    parabok_text::install(parabok_text::Lang::PtBr);
    let mut model = Model::empty();
    let mut detail = why("frase humana");
    detail.beaten_by = vec![BeatenBy {
        variant: hash('b'),
        claim: "sessão gravada".into(),
        gaps: vec![MetricGap {
            name: "uso_real".into(),
            direction: Direction::Higher,
            winner: 5.0,
            loser: 3.0,
        }],
    }];
    model.detail = Some(detail);
    model.screen = Screen::Detail;
    let premise = painted(&model);
    assert!(premise.contains("Motivo não gravado."), "{premise}");
    assert!(premise.contains("uso_real 3 contra 5"), "{premise}");
    assert!(!premise.contains("Rejeitada"), "{premise}");
    model.screen = Screen::Lineage;
    let lineage = painted(&model);
    assert!(lineage.contains("depois  sessão gravada"), "{lineage}");
    assert!(!lineage.contains("aaaaaaaa"), "{lineage}");

    model.compare = Some(CompareReport {
        left: hash('a'),
        right: hash('b'),
        left_claim: "frase humana".into(),
        right_claim: "sessão gravada".into(),
        diff: TreeDiff { added: Vec::new(), removed: Vec::new(), modified: Vec::new() },
        metrics: Vec::new(),
        dominance: ScoreRelation::RightDominates,
    });
    model.screen = Screen::Diff;
    let compared = painted(&model);
    assert!(compared.contains("sessão gravada fica."), "{compared}");
    assert!(!compared.contains("esquerda"), "{compared}");
}

#[test]
fn dashboard_shows_every_box_at_once() {
    parabok_text::install(parabok_text::Lang::EnUs);
    let mut model = campaign();
    model.detail = Some(why("claim a"));
    let screen = painted(&model);
    for title in ["¹Campaigns", "²Frontier 2/5", "Map · 1", "⁴Premise"] {
        assert!(screen.contains(title), "missing {title}\n{screen}");
    }
    assert!(screen.contains("tests ↑"), "{screen}");
    assert!(screen.contains("latency_ms ↓"), "{screen}");
    assert!(screen.contains("hypotheses 5 · frontier 2 · rejected 1"), "{screen}");
}

#[test]
fn map_plots_hypotheses_in_status_colours() {
    parabok_text::install(parabok_text::Lang::EnUs);
    let model = campaign();
    let buffer = buffer(&model);
    let braille = |cell: &ratatui::buffer::Cell| {
        cell.symbol().chars().any(|ch| ('\u{2801}'..='\u{28FF}').contains(&ch))
    };
    let colours: Vec<_> = buffer.content.iter().filter(|cell| braille(cell)).map(|cell| cell.fg).collect();
    for colour in [theme::FRONTIER, theme::SUPERSEDED, theme::REJECTED] {
        assert!(colours.contains(&colour), "no braille point in {colour:?}");
    }
}

#[test]
fn map_waits_for_a_complete_score() {
    parabok_text::install(parabok_text::Lang::EnUs);
    let mut model = campaign();
    model.cloud.retain(|point| point.metrics.is_none());
    let screen = painted(&model);
    assert!(screen.contains("The map appears after a complete score."), "{screen}");
}

#[test]
fn help_overlay_lists_the_keys() {
    parabok_text::install(parabok_text::Lang::EnUs);
    let mut model = campaign();
    model.help = true;
    let screen = painted(&model);
    assert!(screen.contains("Keys"), "{screen}");
    assert!(screen.contains("d compares two"), "{screen}");
}
