use std::time::Instant;

use parabok_app::{App, CloudPoint, CompareReport, FrontierRow, RecallHit, WhyReport};
use parabok_domain::{Hash, MetricSpec, Result};
use ratatui::crossterm::event::KeyCode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Campaigns,
    Frontier,
    Lineage,
    Detail,
    Diff,
    Recall,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    None,
    Quit,
    Reload,
    LoadFrontier(String),
    LoadDetail(Hash),
    Peek(Hash),
    LoadCompare(Hash, Hash),
    LoadFile {
        left: Hash,
        right: Hash,
        path: String,
    },
    Recall {
        campaign: String,
        query: String,
    },
}

#[derive(Clone, Debug)]
pub struct Model {
    pub screen: Screen,
    pub campaigns: Vec<String>,
    pub campaign_idx: usize,
    pub schema: Vec<MetricSpec>,
    pub cloud: Vec<CloudPoint>,
    pub axes: (usize, usize),
    pub frontier: Vec<FrontierRow>,
    pub frontier_idx: usize,
    pub detail: Option<WhyReport>,
    pub lineage_idx: usize,
    pub detail_idx: usize,
    pub diff_left: Option<Hash>,
    pub diff_right: Option<Hash>,
    pub compare: Option<CompareReport>,
    pub diff_paths: Vec<String>,
    pub diff_idx: usize,
    pub file_text: String,
    pub recall_query: String,
    pub recall_hits: Vec<RecallHit>,
    pub recall_idx: usize,
    pub typing: bool,
    pub help: bool,
    pub scroll: u16,
    pub message: String,
    pub refreshed: Instant,
}

impl Model {
    pub fn load(app: &App) -> Result<Self> {
        let mut model = Self::empty();
        model.campaigns = app.campaigns()?;
        if let Some(campaign) = model.campaigns.first().cloned() {
            model.open_campaign(app, &campaign)?;
        }
        if !model.frontier.is_empty() {
            model.screen = Screen::Frontier;
        }
        Ok(model)
    }

    pub fn empty() -> Self {
        Self {
            screen: Screen::Campaigns,
            campaigns: Vec::new(),
            campaign_idx: 0,
            schema: Vec::new(),
            cloud: Vec::new(),
            axes: (0, 1),
            frontier: Vec::new(),
            frontier_idx: 0,
            detail: None,
            lineage_idx: 0,
            detail_idx: 0,
            diff_left: None,
            diff_right: None,
            compare: None,
            diff_paths: Vec::new(),
            diff_idx: 0,
            file_text: String::new(),
            recall_query: String::new(),
            recall_hits: Vec::new(),
            recall_idx: 0,
            typing: false,
            help: false,
            scroll: 0,
            message: String::new(),
            refreshed: Instant::now(),
        }
    }

    pub fn open_campaign(&mut self, app: &App, campaign: &str) -> Result<()> {
        self.schema = app.schema(campaign)?;
        self.axes = (0, if self.schema.len() > 1 { 1 } else { 0 });
        self.frontier = app.frontier(campaign)?;
        self.cloud = app.cloud(campaign)?;
        self.frontier_idx = 0;
        self.detail = match self.frontier.first() {
            Some(row) => Some(app.why(&row.variant)?),
            None => None,
        };
        self.lineage_idx = 0;
        self.refreshed = Instant::now();
        Ok(())
    }

    /// Re-reads the store and keeps the campaign and hypothesis that were selected.
    pub fn reload(&mut self, app: &App) -> Result<()> {
        let campaign = self.selected_campaign().map(str::to_string);
        let picked = self.frontier.get(self.frontier_idx).map(|row| row.variant);
        self.campaigns = app.campaigns()?;
        if campaign.is_none() {
            if let Some(first) = self.campaigns.first().cloned() {
                self.campaign_idx = 0;
                self.open_campaign(app, &first)?;
                self.screen = Screen::Frontier;
            }
            return Ok(());
        }
        if let Some(campaign) = campaign {
            if let Some(index) = self.campaigns.iter().position(|name| *name == campaign) {
                self.campaign_idx = index;
            }
            self.schema = app.schema(&campaign)?;
            self.frontier = app.frontier(&campaign)?;
            self.cloud = app.cloud(&campaign)?;
            let last = self.frontier.len().saturating_sub(1);
            let kept = picked.and_then(|id| self.frontier.iter().position(|row| row.variant == id));
            self.frontier_idx = kept.unwrap_or(self.frontier_idx.min(last));
            let following = picked.is_some() && self.detail.as_ref().map(|d| d.variant) == picked;
            if following && kept.is_none() {
                self.detail = self.frontier.get(self.frontier_idx).map(|row| app.why(&row.variant)).transpose()?;
                self.refreshed = Instant::now();
                return Ok(());
            }
        }
        if let Some(id) = self.detail.as_ref().map(|detail| detail.variant) {
            self.detail = Some(app.why(&id)?);
        }
        self.refreshed = Instant::now();
        Ok(())
    }

    pub fn selected_campaign(&self) -> Option<&str> {
        self.campaigns.get(self.campaign_idx).map(String::as_str)
    }

    /// The hypothesis the map highlights.
    pub fn highlighted(&self) -> Option<Hash> {
        match self.screen {
            Screen::Frontier => self.frontier.get(self.frontier_idx).map(|row| row.variant),
            Screen::Recall => self.recall_hits.get(self.recall_idx).map(|hit| hit.variant),
            _ => self.detail.as_ref().map(|detail| detail.variant),
        }
    }

    pub fn on_key(&mut self, key: KeyCode) -> Command {
        if self.typing {
            return self.on_typing(key);
        }
        if self.help && matches!(key, KeyCode::Esc | KeyCode::Char('?')) {
            self.help = false;
            return Command::None;
        }
        self.message.clear();
        match key {
            KeyCode::Char('q') => Command::Quit,
            KeyCode::Char('g') => Command::Reload,
            KeyCode::Char('?') => {
                self.help = true;
                Command::None
            }
            KeyCode::Char('a') => {
                self.cycle_axes();
                Command::None
            }
            KeyCode::Tab | KeyCode::Right => self.jump(next_screen(self.screen)),
            KeyCode::Left => self.jump(prev_screen(self.screen)),
            KeyCode::Char('1') => self.jump(Screen::Campaigns),
            KeyCode::Char('2') => self.jump(Screen::Frontier),
            KeyCode::Char('3') => self.jump(Screen::Lineage),
            KeyCode::Char('4') => self.jump(Screen::Detail),
            KeyCode::Char('5') => self.jump(Screen::Diff),
            KeyCode::Char('6') => self.jump(Screen::Recall),
            KeyCode::Char('j') | KeyCode::Down => self.step(1),
            KeyCode::Char('k') | KeyCode::Up => self.step(-1),
            KeyCode::PageDown => {
                self.scroll = self.scroll.saturating_add(10);
                Command::None
            }
            KeyCode::PageUp => {
                self.scroll = self.scroll.saturating_sub(10);
                Command::None
            }
            KeyCode::Home => {
                self.scroll = 0;
                Command::None
            }
            KeyCode::Char('/') => {
                self.typing = true;
                self.screen = Screen::Recall;
                Command::None
            }
            KeyCode::Char('d') => self.mark_diff(),
            KeyCode::Enter => self.activate(),
            _ => Command::None,
        }
    }

    fn jump(&mut self, screen: Screen) -> Command {
        self.screen = screen;
        self.scroll = 0;
        Command::None
    }

    fn step(&mut self, delta: isize) -> Command {
        self.move_selection(delta);
        match self.screen {
            Screen::Frontier | Screen::Recall => self.highlighted().map_or(Command::None, Command::Peek),
            _ => Command::None,
        }
    }

    fn cycle_axes(&mut self) {
        let count = self.schema.len();
        if count < 2 {
            return;
        }
        let pairs: Vec<(usize, usize)> = (0..count)
            .flat_map(|x| (0..count).filter(move |y| *y != x).map(move |y| (x, y)))
            .collect();
        let at = pairs.iter().position(|pair| *pair == self.axes).unwrap_or(0);
        self.axes = pairs[(at + 1) % pairs.len()];
    }

    fn on_typing(&mut self, key: KeyCode) -> Command {
        match key {
            KeyCode::Esc => {
                self.typing = false;
                Command::None
            }
            KeyCode::Backspace => {
                self.recall_query.pop();
                Command::None
            }
            KeyCode::Enter => {
                let Some(campaign) = self.selected_campaign().map(str::to_string) else {
                    self.message = parabok_text::tr("pick_campaign").into();
                    return Command::None;
                };
                Command::Recall {
                    campaign,
                    query: self.recall_query.clone(),
                }
            }
            KeyCode::Char(ch) => {
                self.recall_query.push(ch);
                Command::None
            }
            _ => Command::None,
        }
    }

    fn move_selection(&mut self, delta: isize) {
        let len = self.current_len();
        if len == 0 {
            return;
        }
        let slot = self.current_index();
        let next = (*slot as isize + delta).clamp(0, len as isize - 1) as usize;
        *slot = next;
    }

    fn current_len(&self) -> usize {
        match self.screen {
            Screen::Campaigns => self.campaigns.len(),
            Screen::Frontier => self.frontier.len(),
            Screen::Lineage => self
                .detail
                .as_ref()
                .map(|detail| detail.parents.len() + detail.children.len())
                .unwrap_or(0),
            Screen::Detail => 1,
            Screen::Diff => self.diff_paths.len(),
            Screen::Recall => self.recall_hits.len(),
        }
    }

    fn current_index(&mut self) -> &mut usize {
        match self.screen {
            Screen::Campaigns => &mut self.campaign_idx,
            Screen::Frontier => &mut self.frontier_idx,
            Screen::Lineage => &mut self.lineage_idx,
            Screen::Detail => &mut self.detail_idx,
            Screen::Diff => &mut self.diff_idx,
            Screen::Recall => &mut self.recall_idx,
        }
    }

    fn mark_diff(&mut self) -> Command {
        let Some(id) = self.selected_variant() else {
            self.message = parabok_text::tr("none_chosen").into();
            return Command::None;
        };
        if self.diff_left.is_none() {
            self.diff_left = Some(id);
            let claim = self.claim_of(&id);
            self.message = if claim.is_empty() {
                parabok_text::tr("first_marked").into()
            } else {
                parabok_text::fill("first_named", &[("claim", claim.as_str())])
            };
            return Command::None;
        }
        self.diff_right = Some(id);
        let left = self.diff_left.unwrap();
        self.diff_left = None;
        Command::LoadCompare(left, id)
    }

    fn activate(&mut self) -> Command {
        match self.screen {
            Screen::Campaigns => {
                let Some(campaign) = self.selected_campaign().map(str::to_string) else {
                    return Command::None;
                };
                Command::LoadFrontier(campaign)
            }
            Screen::Frontier | Screen::Recall => {
                let Some(id) = self.selected_variant() else {
                    return Command::None;
                };
                Command::LoadDetail(id)
            }
            Screen::Lineage => {
                let Some(id) = self.lineage_variant() else {
                    return Command::None;
                };
                Command::LoadDetail(id)
            }
            Screen::Diff => {
                let (Some(left), Some(right)) = (
                    self.compare.as_ref().map(|item| item.left),
                    self.compare.as_ref().map(|item| item.right),
                ) else {
                    return Command::None;
                };
                let Some(path) = self.diff_paths.get(self.diff_idx).cloned() else {
                    return Command::None;
                };
                Command::LoadFile { left, right, path }
            }
            Screen::Detail => Command::None,
        }
    }

    fn selected_variant(&self) -> Option<Hash> {
        match self.screen {
            Screen::Frontier => self.frontier.get(self.frontier_idx).map(|row| row.variant),
            Screen::Recall => self.recall_hits.get(self.recall_idx).map(|hit| hit.variant),
            Screen::Detail => self.detail.as_ref().map(|detail| detail.variant),
            _ => self.frontier.get(self.frontier_idx).map(|row| row.variant),
        }
    }

    fn lineage_variant(&self) -> Option<Hash> {
        let detail = self.detail.as_ref()?;
        let mut ids = detail.parents.clone();
        ids.extend(detail.children.iter().copied());
        ids.get(self.lineage_idx).copied()
    }

    fn claim_of(&self, id: &Hash) -> String {
        if let Some(point) = self.cloud.iter().find(|point| point.variant == *id) {
            return point.claim.clone();
        }
        if let Some(row) = self.frontier.iter().find(|row| row.variant == *id) {
            return row.claim.clone();
        }
        if let Some(hit) = self.recall_hits.iter().find(|hit| hit.variant == *id) {
            return hit.claim.clone();
        }
        if let Some(detail) = &self.detail {
            if detail.variant == *id {
                return detail.claim.clone();
            }
            if let Some(index) = detail.parents.iter().position(|parent| parent == id) {
                return detail.parent_claims.get(index).cloned().unwrap_or_default();
            }
            if let Some(index) = detail.children.iter().position(|child| child == id) {
                return detail.child_claims.get(index).cloned().unwrap_or_default();
            }
        }
        if let Some(compare) = &self.compare {
            if compare.left == *id {
                return compare.left_claim.clone();
            }
            if compare.right == *id {
                return compare.right_claim.clone();
            }
        }
        String::new()
    }
}

fn next_screen(screen: Screen) -> Screen {
    match screen {
        Screen::Campaigns => Screen::Frontier,
        Screen::Frontier => Screen::Lineage,
        Screen::Lineage => Screen::Detail,
        Screen::Detail => Screen::Diff,
        Screen::Diff => Screen::Recall,
        Screen::Recall => Screen::Campaigns,
    }
}

fn prev_screen(screen: Screen) -> Screen {
    match screen {
        Screen::Campaigns => Screen::Recall,
        Screen::Frontier => Screen::Campaigns,
        Screen::Lineage => Screen::Frontier,
        Screen::Detail => Screen::Lineage,
        Screen::Diff => Screen::Detail,
        Screen::Recall => Screen::Diff,
    }
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
