// Promote refuses off the frontier and survives a stop. obsidian-vault/13-Formal-Specs/CD-PRBK-24/PromoteCrash.tla
use std::path::Path;

use parabok_domain::{
    Begun, DestKind, Hash, PromotionKey, PromotionRequest, PromotionView, Result, StoredVariant,
    is_complete,
};

use crate::place::write_tree;
use crate::{App, PromoteReport};

impl App {
    /// `force` is the reason a human gave to promote off the frontier; None means no force.
    pub fn promote_dest(
        &self,
        variant: &Hash,
        dest: &Path,
        force: Option<&str>,
    ) -> Result<PromoteReport> {
        let stored = self.ports.variants.get_variant(variant)?;
        self.ports.checkout.create_dirs(dest)?;
        let key = self.promotion_key(variant, dest, DestKind::Dir)?;
        let view = match self.begin(&key, force)? {
            Begun::Done(view) => return Ok(report(&view, dest, 0, false, true)),
            Begun::Fresh(view) | Begun::Resume(view) => view,
        };
        let files = write_tree(self, stored.variant.tree, dest, None)?;
        self.ports
            .promotions
            .finish_promotion(&key, self.ports.clock.now_millis())?;
        Ok(report(&view, dest, files.len(), false, false))
    }

    pub fn promote_git(
        &self,
        variant: &Hash,
        dest: &Path,
        force: Option<&str>,
    ) -> Result<PromoteReport> {
        if !self.ports.git.is_work_tree(dest)? {
            return Err(parabok_domain::coded(
                &parabok_domain::INVALID_INPUT,
                "destination is not a git work tree",
            )
            .ctx("path", dest.display().to_string()));
        }
        let stored = self.ports.variants.get_variant(variant)?;
        let key = self.promotion_key(variant, dest, DestKind::Git)?;
        let view = match self.begin(&key, force)? {
            Begun::Done(view) => return Ok(report(&view, dest, 0, true, true)),
            Begun::Fresh(view) | Begun::Resume(view) => view,
        };
        let files = write_tree(self, stored.variant.tree, dest, None)?;
        let commit = self.commit_once(&stored, dest, &files)?;
        let now = self.ports.clock.now_millis();
        self.ports.promotions.record_commit(&key, &commit, now)?;
        self.ports.promotions.finish_promotion(&key, now)?;
        let mut view = view;
        view.commit = Some(commit);
        Ok(report(&view, dest, files.len(), true, false))
    }

    fn begin(&self, key: &PromotionKey, force: Option<&str>) -> Result<Begun> {
        let request = PromotionRequest {
            key: key.clone(),
            force_reason: force.map(str::to_string),
        };
        self.ports
            .promotions
            .begin_promotion(&request, self.ports.clock.now_millis())
    }

    fn promotion_key(&self, variant: &Hash, dest: &Path, kind: DestKind) -> Result<PromotionKey> {
        let canonical = self.ports.checkout.canonical(dest)?;
        let dest = canonical.to_str().ok_or_else(|| {
            parabok_domain::coded(&parabok_domain::INVALID_INPUT, "destination is not utf-8")
        })?;
        Ok(PromotionKey {
            variant: *variant,
            dest: dest.to_string(),
            kind,
        })
    }

    /// The commit for the variant: the one already in history, or the one made now.
    fn commit_once(
        &self,
        stored: &StoredVariant,
        dest: &Path,
        files: &[parabok_domain::TreeFile],
    ) -> Result<String> {
        let line = format!("variant {}", stored.variant.id()?);
        if let Some(found) = self.ports.git.find_commit(dest, &line)? {
            return Ok(found);
        }
        let message = self.commit_message(stored, &line)?;
        let paths: Vec<String> = files.iter().map(|file| file.path.clone()).collect();
        let made = self
            .ports
            .git
            .commit_paths(dest, &paths, &message, &stored.variant.agent);
        // Another promote may have committed between the lookup and here.
        let found = self.ports.git.find_commit(dest, &line)?;
        match (made, found) {
            (Ok(()), Some(found)) | (Err(_), Some(found)) => Ok(found),
            (Ok(()), None) => Err(parabok_domain::coded(
                &parabok_domain::INTERNAL,
                "the commit was made but its variant line is not in history",
            )
            .ctx("path", dest.display().to_string())),
            (Err(err), None) => Err(err),
        }
    }

    fn commit_message(&self, stored: &StoredVariant, line: &str) -> Result<String> {
        let id = stored.variant.id()?;
        let schema = self.ports.campaigns.schema_of(&stored.campaign)?;
        let trials = self.ports.trials.trials_of(&id)?;
        let metrics = trials
            .iter()
            .find(|trial| is_complete(&schema, &trial.trial.metrics))
            .map(|trial| trial.trial.metrics.clone());
        let mut message = stored.variant.premise.claim.clone();
        message.push_str("\n\n");
        if let Some(metrics) = metrics {
            for (name, value) in metrics {
                message.push_str(&format!("{name}={value}\n"));
            }
        }
        message.push_str(&format!("\n{line}\n"));
        Ok(message)
    }
}

fn report(
    view: &PromotionView,
    dest: &Path,
    files: usize,
    git: bool,
    already_promoted: bool,
) -> PromoteReport {
    PromoteReport {
        variant: view.key.variant,
        dest: dest.to_path_buf(),
        files,
        git,
        already_promoted,
        status: view.status.clone(),
        forced: view.forced,
        reason: view.reason.clone(),
        commit: view.commit.clone(),
    }
}
