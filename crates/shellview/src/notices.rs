//! The notices of the status bar (docs/ux/avaliacao-ux-ui.md, 9.2): one at
//! a time, the newest on top. Information goes after 3 s, a notice with an
//! action after 6 s, and an error stays until it is closed.

use std::time::{Duration, Instant};

const SHORT: Duration = Duration::from_secs(3);
const WITH_ACTION: Duration = Duration::from_secs(6);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Info,
    Ok,
    #[expect(dead_code, reason = "the catalog warns from phase R2 on")]
    Warn,
    Error,
}

/// What the button of a notice does; `A` is the app's own action type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action<A> {
    pub label: String,
    pub run: A,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice<A> {
    pub kind: Kind,
    pub text: String,
    pub action: Option<Action<A>>,
    shown: Instant,
}

impl<A> Notice<A> {
    /// When the notice goes by itself; never for an error.
    fn ends(&self) -> Option<Instant> {
        match (self.kind, &self.action) {
            (Kind::Error, _) => None,
            (_, Some(_)) => Some(self.shown + WITH_ACTION),
            (_, None) => Some(self.shown + SHORT),
        }
    }
}

#[derive(Debug)]
pub struct Notices<A> {
    stack: Vec<Notice<A>>,
}

impl<A> Default for Notices<A> {
    fn default() -> Self {
        Self { stack: Vec::new() }
    }
}

impl<A> Notices<A> {
    /// The new notice replaces the shown one unless that is an error, which
    /// waits underneath and comes back when the new one goes.
    pub fn push(&mut self, kind: Kind, text: impl Into<String>, action: Option<Action<A>>, now: Instant) {
        self.stack.retain(|notice| notice.kind == Kind::Error);
        self.stack.push(Notice { kind, text: text.into(), action, shown: now });
    }

    pub fn error(&mut self, text: impl Into<String>, now: Instant) {
        self.push(Kind::Error, text, None, now);
    }

    /// The notice to show at `now`, after dropping the ones whose time is up.
    pub fn current(&mut self, now: Instant) -> Option<&Notice<A>> {
        self.stack.retain(|notice| notice.ends().is_none_or(|end| now < end));
        self.stack.last()
    }

    /// How long until the shown notice goes, to redraw then.
    pub fn next_change(&self, now: Instant) -> Option<Duration> {
        self.stack.last()?.ends().map(|end| end.saturating_duration_since(now))
    }

    /// Closes the shown notice, by its close button or its action, and hands
    /// over the action.
    pub fn dismiss(&mut self) -> Option<A> {
        self.stack.pop()?.action.map(|action| action.run)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    fn text(notices: &mut Notices<u8>, now: Instant) -> Option<String> {
        notices.current(now).map(|notice| notice.text.clone())
    }

    #[test]
    fn info_goes_after_three_seconds() {
        let start = Instant::now();
        let mut notices = Notices::<u8>::default();
        notices.push(Kind::Info, "saved", None, start);
        assert_eq!(text(&mut notices, at(start, 2_999)).as_deref(), Some("saved"));
        assert_eq!(notices.next_change(at(start, 2_000)), Some(Duration::from_secs(1)));
        assert_eq!(text(&mut notices, at(start, 3_000)), None);
    }

    #[test]
    fn a_notice_with_an_action_stays_six_seconds() {
        let start = Instant::now();
        let mut notices = Notices::default();
        let reopen = Action { label: "Reopen".into(), run: 7 };
        notices.push(Kind::Ok, "closed", Some(reopen), start);
        assert!(text(&mut notices, at(start, 5_999)).is_some());
        assert_eq!(text(&mut notices, at(start, 6_000)), None);
    }

    #[test]
    fn an_error_stays_until_closed() {
        let start = Instant::now();
        let mut notices = Notices::<u8>::default();
        notices.error("refused", start);
        assert_eq!(notices.next_change(start), None);
        assert_eq!(text(&mut notices, at(start, 3_600_000)).as_deref(), Some("refused"));
        assert_eq!(notices.dismiss(), None);
        assert_eq!(text(&mut notices, start), None);
    }

    #[test]
    fn the_newest_replaces_the_shown_one() {
        let start = Instant::now();
        let mut notices = Notices::<u8>::default();
        notices.push(Kind::Info, "first", None, start);
        notices.push(Kind::Ok, "second", None, at(start, 1_000));
        assert_eq!(text(&mut notices, at(start, 1_000)).as_deref(), Some("second"));
        // The first one does not come back when the second goes.
        assert_eq!(text(&mut notices, at(start, 4_000)), None);
    }

    #[test]
    fn an_error_comes_back_when_the_newer_notice_goes() {
        let start = Instant::now();
        let mut notices = Notices::<u8>::default();
        notices.error("refused", start);
        notices.push(Kind::Info, "copied", None, at(start, 1_000));
        assert_eq!(text(&mut notices, at(start, 1_000)).as_deref(), Some("copied"));
        assert_eq!(text(&mut notices, at(start, 4_000)).as_deref(), Some("refused"));
    }

    #[test]
    fn dismissing_hands_over_the_action() {
        let start = Instant::now();
        let mut notices = Notices::default();
        notices.push(Kind::Info, "closed", Some(Action { label: "Reopen".into(), run: 3 }), start);
        assert_eq!(notices.dismiss(), Some(3));
        assert_eq!(text(&mut notices, start), None);
    }
}
