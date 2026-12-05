use std::collections::VecDeque;

use chrono::{DateTime, Local, NaiveDate, TimeDelta, Timelike};
use whisperia_proto::PeerId;

use crate::app::{ChatLine, Line, Said};

const ONE_GROUP_LASTS_SECONDS: i64 = 5 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sender {
    Me,
    Here(PeerId),
    Gone,
}

pub(crate) fn sender_of(said: &Said, here: impl Fn(PeerId) -> bool) -> Sender {
    match (said.mine, said.from) {
        (true, _) => Sender::Me,
        (false, Some(id)) if here(id) => Sender::Here(id),
        (false, _) => Sender::Gone,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Standing {
    Head,
    Later { stamped: bool },
    Note { after_a_note: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Mark {
    pub standing: Standing,
    pub new_day: bool,
    pub links: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Change {
    pub removed: usize,
    pub added: usize,
    pub first_changed: bool,
    pub anew: bool,
}

#[derive(Debug, Default)]
pub(super) struct Marks {
    from: u64,
    marks: VecDeque<Mark>,
    head_at: Option<DateTime<Local>>,
}

fn same_sender(before: &Said, after: &Said) -> bool {
    before.who == after.who && before.mine == after.mine
}

fn same_minute(before: DateTime<Local>, after: DateTime<Local>) -> bool {
    before.date_naive() == after.date_naive()
        && before.hour() == after.hour()
        && before.minute() == after.minute()
}

fn within_one_group(head_at: DateTime<Local>, at: DateTime<Local>) -> bool {
    let since = at - head_at;
    since >= TimeDelta::zero() && since < TimeDelta::seconds(ONE_GROUP_LASTS_SECONDS)
}

impl Marks {
    pub(super) fn len(&self) -> usize {
        self.marks.len()
    }

    pub(super) fn at(&self, index: usize) -> Option<Mark> {
        self.marks.get(index).copied()
    }

    pub(super) fn index_of(&self, number: u64) -> Option<usize> {
        let index = usize::try_from(number.checked_sub(self.from)?).ok()?;
        (index < self.marks.len()).then_some(index)
    }

    pub(super) fn with_links(&self) -> impl Iterator<Item = usize> + '_ {
        self.marks
            .iter()
            .enumerate()
            .filter(|(_, mark)| mark.links)
            .map(|(index, _)| index)
    }

    pub(super) fn follow(&mut self, lines: &[ChatLine]) -> Change {
        let known = self.marks.len();
        let until = self.from + known as u64;
        let (from, new_until) = match (lines.first(), lines.last()) {
            (Some(first), Some(last)) => (first.number, last.number + 1),
            _ => (until, until),
        };
        let continues = from >= self.from && from <= until && new_until >= until;
        if !continues {
            self.marks.clear();
            self.head_at = None;
            self.from = from;
            self.write(lines, 0);
            return Change {
                removed: known,
                added: lines.len(),
                first_changed: false,
                anew: true,
            };
        }
        let removed = (from - self.from) as usize;
        self.marks.drain(..removed);
        self.from = from;
        let first_changed = removed > 0 && self.begin_again();
        let kept = self.marks.len();
        self.write(lines, kept);
        Change {
            removed,
            added: self.marks.len() - kept,
            first_changed,
            anew: false,
        }
    }

    fn begin_again(&mut self) -> bool {
        let Some(first) = self.marks.front_mut() else {
            return false;
        };
        let before = *first;
        first.new_day = false;
        first.standing = match first.standing {
            Standing::Head | Standing::Later { .. } => Standing::Head,
            Standing::Note { .. } => Standing::Note {
                after_a_note: false,
            },
        };
        *first != before
    }

    fn write(&mut self, lines: &[ChatLine], from: usize) {
        for at in from..lines.len() {
            let before = at.checked_sub(1).and_then(|before| lines.get(before));
            let mark = self.mark(before, &lines[at]);
            self.marks.push_back(mark);
        }
    }

    fn mark(&mut self, before: Option<&ChatLine>, line: &ChatLine) -> Mark {
        let new_day = before.is_some_and(|before| before.at.date_naive() != line.at.date_naive());
        let (standing, links) = match &line.what {
            Line::Said(said) => {
                let goes_on = match (before.map(|before| &before.what), self.head_at) {
                    (Some(Line::Said(earlier)), Some(head_at)) => {
                        !new_day && same_sender(earlier, said) && within_one_group(head_at, line.at)
                    }
                    _ => false,
                };
                let standing = match (goes_on, before) {
                    (true, Some(before)) => Standing::Later {
                        stamped: !same_minute(before.at, line.at),
                    },
                    _ => {
                        self.head_at = Some(line.at);
                        Standing::Head
                    }
                };
                (standing, said.message.links().next().is_some())
            }
            Line::Note { .. } => {
                self.head_at = None;
                let after_a_note =
                    !new_day && before.is_some_and(|b| matches!(b.what, Line::Note { .. }));
                (Standing::Note { after_a_note }, false)
            }
        };
        Mark {
            standing,
            new_day,
            links,
        }
    }
}

pub(super) fn time_of(at: DateTime<Local>) -> String {
    at.format("%H:%M").to_string()
}

pub(super) fn day_in_words(day: NaiveDate, today: NaiveDate) -> String {
    match (today - day).num_days() {
        0 => "Today".to_owned(),
        1 => "Yesterday".to_owned(),
        _ if chrono::Datelike::year(&day) == chrono::Datelike::year(&today) => {
            day.format("%-d %B").to_string()
        }
        _ => day.format("%-d %B %Y").to_string(),
    }
}

#[cfg(test)]
pub(super) mod tests {
    use chrono::TimeZone;
    use whisperia_proto::control::{Avatar, ChatText, Name};

    use super::*;
    use crate::app::{About, Message};

    pub(in super::super) fn message(text: &str) -> Message {
        Message::from(&ChatText::new(text).unwrap())
    }

    fn noon() -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 11, 12, 12, 0, 0).unwrap()
    }

    pub(in super::super) fn line(number: u64, seconds: i64, what: Line) -> ChatLine {
        ChatLine {
            number,
            at: noon() + TimeDelta::seconds(seconds),
            what,
        }
    }

    fn said_by(from: Option<PeerId>, who: &str, mine: bool) -> Said {
        Said {
            from,
            who: Name::new(who).unwrap(),
            avatar: Avatar::None,
            message: message("hi"),
            mine,
        }
    }

    pub(in super::super) fn said(who: &str, mine: bool) -> Line {
        Line::Said(said_by(None, who, mine))
    }

    pub(in super::super) fn note() -> Line {
        Line::Note {
            about: About::Joined,
            text: "Octopus joined".into(),
        }
    }

    fn standings(marks: &Marks) -> Vec<Standing> {
        (0..marks.len())
            .filter_map(|at| marks.at(at))
            .map(|mark| mark.standing)
            .collect()
    }

    const HEAD: Standing = Standing::Head;
    const LATER: Standing = Standing::Later { stamped: false };
    const STAMPED: Standing = Standing::Later { stamped: true };
    const NOTE: Standing = Standing::Note {
        after_a_note: false,
    };

    #[test]
    fn a_message_belongs_to_its_sender_while_they_are_in_the_room() {
        let fox = said_by(Some(7), "Fox", false);
        assert_eq!(sender_of(&fox, |id| id == 7), Sender::Here(7));
        assert_eq!(sender_of(&fox, |_| false), Sender::Gone);
        assert_eq!(
            sender_of(&said_by(None, "Fox", false), |_| true),
            Sender::Gone
        );
    }

    #[test]
    fn ones_own_message_belongs_to_oneself() {
        let mine = said_by(Some(3), "Panda", true);
        assert_eq!(sender_of(&mine, |_| false), Sender::Me);
    }

    #[test]
    fn lines_of_one_person_close_in_time_make_one_group() {
        let lines = [
            line(0, 0, said("Fox", false)),
            line(1, 10, said("Fox", false)),
            line(2, 20, said("Panda", true)),
            line(3, 30, note()),
            line(4, 31, said("Panda", true)),
            line(5, 32, said("Panda", true)),
            line(6, 33, said("Panda", false)),
        ];
        let mut marks = Marks::default();
        marks.follow(&lines);
        assert_eq!(
            standings(&marks),
            [HEAD, LATER, HEAD, NOTE, HEAD, LATER, HEAD]
        );
    }

    #[test]
    fn a_group_ends_five_minutes_after_it_began_however_much_is_said() {
        let lines: Vec<ChatLine> = (0..8)
            .map(|n| line(n, n as i64 * 50, said("Fox", false)))
            .collect();
        let mut marks = Marks::default();
        marks.follow(&lines);
        assert_eq!(
            standings(&marks),
            [HEAD, LATER, STAMPED, STAMPED, STAMPED, STAMPED, HEAD, LATER]
        );
    }

    #[test]
    fn a_later_line_tells_its_time_when_the_minute_has_changed() {
        let lines = [
            line(0, 0, said("Fox", false)),
            line(1, 59, said("Fox", false)),
            line(2, 60, said("Fox", false)),
            line(3, 61, said("Fox", false)),
        ];
        let mut marks = Marks::default();
        marks.follow(&lines);
        assert_eq!(standings(&marks), [HEAD, LATER, STAMPED, LATER]);
    }

    #[test]
    fn notes_in_a_row_stand_together() {
        let lines = [
            line(0, 0, note()),
            line(1, 1, note()),
            line(2, 2, said("Fox", false)),
            line(3, 3, note()),
        ];
        let mut marks = Marks::default();
        marks.follow(&lines);
        assert_eq!(
            standings(&marks),
            [NOTE, Standing::Note { after_a_note: true }, HEAD, NOTE]
        );
    }

    #[test]
    fn the_first_line_of_another_day_is_marked_and_begins_a_group() {
        let a_day = 24 * 60 * 60;
        let lines = [
            line(0, a_day - 43_260, said("Fox", false)),
            line(1, a_day - 43_200 + 30, said("Fox", false)),
        ];
        let mut marks = Marks::default();
        marks.follow(&lines);
        assert_eq!(standings(&marks), [HEAD, HEAD]);
        assert_eq!(
            [marks.at(0).unwrap().new_day, marks.at(1).unwrap().new_day],
            [false, true]
        );
    }

    #[test]
    fn only_new_lines_are_marked_and_old_ones_stay_as_they_were() {
        let mut lines = vec![
            line(0, 0, said("Fox", false)),
            line(1, 1, said("Fox", false)),
        ];
        let mut marks = Marks::default();
        assert_eq!(
            marks.follow(&lines),
            Change {
                added: 2,
                ..Change::default()
            }
        );
        lines.push(line(2, 2, said("Fox", false)));
        assert_eq!(
            marks.follow(&lines),
            Change {
                added: 1,
                ..Change::default()
            }
        );
        assert_eq!(marks.follow(&lines), Change::default());
        assert_eq!(standings(&marks), [HEAD, LATER, LATER]);
    }

    #[test]
    fn a_line_left_first_when_older_ones_are_dropped_begins_the_chat() {
        let mut lines = vec![
            line(0, 0, said("Fox", false)),
            line(1, 1, said("Fox", false)),
            line(2, 2, said("Fox", false)),
        ];
        let mut marks = Marks::default();
        marks.follow(&lines);
        lines.remove(0);
        lines.push(line(3, 3, said("Fox", false)));
        assert_eq!(
            marks.follow(&lines),
            Change {
                removed: 1,
                added: 1,
                first_changed: true,
                anew: false
            }
        );
        assert_eq!(standings(&marks), [HEAD, LATER, LATER]);
        assert_eq!(marks.index_of(1), Some(0));
        assert_eq!(marks.index_of(0), None);
        assert_eq!(marks.index_of(4), None);
    }

    #[test]
    fn the_chat_of_another_room_is_marked_from_its_beginning() {
        let mut marks = Marks::default();
        marks.follow(&[
            line(5, 0, said("Fox", false)),
            line(6, 1, said("Fox", false)),
        ]);
        let change = marks.follow(&[line(0, 2, said("Owl", false))]);
        assert_eq!(
            change,
            Change {
                removed: 2,
                added: 1,
                first_changed: false,
                anew: true
            }
        );
        assert_eq!(standings(&marks), [HEAD]);
        assert_eq!(marks.index_of(0), Some(0));
    }

    #[test]
    fn lines_with_links_are_the_ones_whose_previews_may_come() {
        let with_link = Line::Said(Said {
            message: message("see https://example.org"),
            ..said_by(None, "Fox", false)
        });
        let mut marks = Marks::default();
        marks.follow(&[
            line(0, 0, said("Fox", false)),
            line(1, 1, with_link),
            line(2, 2, note()),
        ]);
        assert_eq!(marks.with_links().collect::<Vec<_>>(), [1]);
    }

    #[test]
    fn a_day_is_called_by_how_long_ago_it_was() {
        let day = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let today = day(2026, 11, 12);
        assert_eq!(day_in_words(today, today), "Today");
        assert_eq!(day_in_words(day(2026, 11, 11), today), "Yesterday");
        assert_eq!(day_in_words(day(2026, 11, 3), today), "3 November");
        assert_eq!(day_in_words(day(2025, 12, 31), today), "31 December 2025");
    }
}
