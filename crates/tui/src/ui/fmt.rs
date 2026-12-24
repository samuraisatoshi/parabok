use parabok_app::{BeatenBy, CompareReport};
use parabok_domain::{Direction, EdgeKind, ScoreRelation};

pub fn arrow(direction: Direction) -> &'static str {
    match direction {
        Direction::Higher => "↑",
        Direction::Lower => "↓",
    }
}

pub fn number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else if value.abs() >= 100.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.3}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    }
}

pub fn number_opt(value: Option<f64>) -> String {
    value.map(number).unwrap_or_else(|| "-".into())
}

pub fn count_label(count: usize) -> String {
    if count == 0 {
        parabok_text::tr("none_count").to_string()
    } else {
        count.to_string()
    }
}

pub fn agent_name(agent: &str) -> &str {
    if agent.is_empty() {
        parabok_text::tr("agent_unknown")
    } else {
        agent
    }
}

pub fn origin(edge: EdgeKind) -> String {
    let text = match edge {
        EdgeKind::Seed => parabok_text::tr("origin_seed"),
        EdgeKind::Mutate => parabok_text::tr("origin_mutate"),
        EdgeKind::Revert => parabok_text::tr("origin_revert"),
        EdgeKind::RevisePremise => parabok_text::tr("origin_revise"),
        EdgeKind::Synthesize => parabok_text::tr("origin_synthesize"),
    };
    parabok_text::fill("origin_prefix", &[("text", text)])
}

pub fn verdict(compare: &CompareReport) -> String {
    match compare.dominance {
        ScoreRelation::LeftDominates => {
            parabok_text::fill("stays", &[("claim", compare.left_claim.as_str())])
        }
        ScoreRelation::RightDominates => {
            parabok_text::fill("stays", &[("claim", compare.right_claim.as_str())])
        }
        ScoreRelation::Tie => parabok_text::fill(
            "tie_both",
            &[
                ("left", compare.left_claim.as_str()),
                ("right", compare.right_claim.as_str()),
            ],
        ),
        ScoreRelation::Incomparable => parabok_text::tr("incomparable").to_string(),
        ScoreRelation::Incomplete => parabok_text::tr("missing_measure_which").to_string(),
    }
}

pub fn beaten_sentence(winner: &BeatenBy) -> String {
    let head = parabok_text::fill("beaten_by_gap", &[("claim", winner.claim.as_str())]);
    let gaps = winner
        .gaps
        .iter()
        .map(|gap| {
            let sense = match gap.direction {
                Direction::Higher => parabok_text::tr("higher_better"),
                Direction::Lower => parabok_text::tr("lower_better"),
            };
            parabok_text::fill(
                "against",
                &[
                    ("name", gap.name.as_str()),
                    ("loser", &number(gap.loser)),
                    ("winner", &number(gap.winner)),
                    ("sense", sense),
                ],
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    if gaps.is_empty() { head } else { format!("{head} {gaps}") }
}
