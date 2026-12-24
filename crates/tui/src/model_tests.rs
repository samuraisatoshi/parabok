use super::*;
use parabok_domain::Direction;

fn hash(byte: char) -> Hash {
    Hash::parse(&byte.to_string().repeat(64)).unwrap()
}

#[test]
fn quit_and_move_selection() {
    let mut model = Model::empty();
    model.campaigns = vec!["one".into(), "two".into()];
    assert_eq!(model.on_key(KeyCode::Char('q')), Command::Quit);
    model.on_key(KeyCode::Char('j'));
    assert_eq!(model.campaign_idx, 1);
    model.on_key(KeyCode::Char('j'));
    assert_eq!(model.campaign_idx, 1);
    model.on_key(KeyCode::Char('k'));
    assert_eq!(model.campaign_idx, 0);
}

#[test]
fn diff_mark_names_the_premise() {
    parabok_text::install(parabok_text::Lang::PtBr);
    let mut model = Model::empty();
    model.screen = Screen::Frontier;
    model.frontier = vec![FrontierRow {
        variant: hash('a'),
        claim: "frase humana".into(),
        metrics: Default::default(),
    }];
    assert_eq!(model.on_key(KeyCode::Char('d')), Command::None);
    assert_eq!(model.message, "Primeira: frase humana. Aperte d na outra.");
    model.typing = true;
    model.campaigns.clear();
    model.on_key(KeyCode::Enter);
    assert_eq!(model.message, "Escolha uma campanha.");
}

#[test]
fn moving_on_the_frontier_previews_the_premise() {
    let mut model = Model::empty();
    model.screen = Screen::Frontier;
    model.frontier = ['a', 'b']
        .into_iter()
        .map(|byte| FrontierRow {
            variant: hash(byte),
            claim: byte.to_string(),
            metrics: Default::default(),
        })
        .collect();
    assert_eq!(model.on_key(KeyCode::Down), Command::Peek(hash('b')));
    assert_eq!(model.screen, Screen::Frontier);
}

#[test]
fn axes_cycle_through_every_metric_pair() {
    let mut model = Model::empty();
    model.schema = ["a", "b", "c"]
        .into_iter()
        .map(|name| MetricSpec {
            name: name.into(),
            direction: Direction::Higher,
        })
        .collect();
    let mut seen = vec![model.axes];
    for _ in 0..5 {
        model.on_key(KeyCode::Char('a'));
        seen.push(model.axes);
    }
    assert_eq!(seen, vec![(0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1)]);
    model.on_key(KeyCode::Char('a'));
    assert_eq!(model.axes, (0, 1));
}

#[test]
fn help_opens_and_closes() {
    let mut model = Model::empty();
    model.on_key(KeyCode::Char('?'));
    assert!(model.help);
    model.on_key(KeyCode::Esc);
    assert!(!model.help);
}
