//! CLI presentation policy shared by MRN and TSS.
mod mrn;
mod plan;
mod tss;

use crate::ocd::options::Verbosity;
use crate::ocd::plan::Plan;
use indicatif::ProgressBar;

#[derive(Debug)]
pub struct Output {
    verbosity: Verbosity,
}

impl Output {
    pub(crate) const fn new(verbosity: Verbosity) -> Self {
        Self { verbosity }
    }

    pub(crate) fn plan(&self, plan: &Plan) {
        let count = plan.changes.len();
        if count == 0 {
            if self.verbosity >= Verbosity::Medium {
                println!("No changes planned.");
            }
            return;
        }
        match self.verbosity {
            Verbosity::Silent => {}
            Verbosity::Low | Verbosity::Medium => print!("{}", plan::render_short(plan)),
            Verbosity::High | Verbosity::Debug => print!("{}", plan::render_long(plan)),
        }
        if self.verbosity >= Verbosity::Medium {
            let noun = if count == 1 { "action" } else { "actions" };
            println!("\n{count} {noun} planned.");
        }
    }

    pub(crate) fn progress_bar(&self, total: usize) -> ProgressBar {
        if self.verbosity == Verbosity::Silent {
            return ProgressBar::hidden();
        }
        ProgressBar::new(u64::try_from(total).unwrap_or(u64::MAX))
    }

    pub(crate) fn warning(error: &anyhow::Error) {
        eprintln!("warning: {error:#}");
    }

    pub(crate) fn creating_undo_script(&self) {
        if self.verbosity >= Verbosity::Medium {
            println!("Creating undo script.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silent_progress_bar_is_hidden() {
        let bar = Output::new(Verbosity::Silent).progress_bar(5);
        assert!(bar.is_hidden());
        assert_eq!(bar.length(), None);
    }

    #[test]
    fn non_silent_progress_bar_tracks_total_actions() {
        for verbosity in [
            Verbosity::Low,
            Verbosity::Medium,
            Verbosity::High,
            Verbosity::Debug,
        ] {
            let bar = Output::new(verbosity).progress_bar(4);
            assert_eq!(bar.length(), Some(4));
            assert_eq!(bar.position(), 0);
            bar.inc(1);
            assert_eq!(bar.position(), 1);
            bar.finish_and_clear();
        }
    }
}
