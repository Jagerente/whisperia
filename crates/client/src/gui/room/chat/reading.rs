use crate::app::{ChatLine, Line};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Reading {
    read: Option<u64>,
    divider: Option<u64>,
}

fn newest(lines: &[ChatLine]) -> Option<u64> {
    lines.last().map(|line| line.number)
}

fn said_by_others(line: &ChatLine) -> bool {
    matches!(&line.what, Line::Said(said) if !said.mine)
}

impl Reading {
    pub(super) fn all_of(lines: &[ChatLine]) -> Self {
        Self {
            read: newest(lines),
            divider: None,
        }
    }

    fn news<'a>(&self, lines: &'a [ChatLine]) -> impl Iterator<Item = &'a ChatLine> {
        let read = self.read;
        lines
            .iter()
            .rev()
            .take_while(move |line| read.is_none_or(|read| line.number > read))
            .filter(|line| said_by_others(line))
    }

    pub(super) fn unread(&self, lines: &[ChatLine]) -> usize {
        self.news(lines).count()
    }

    pub(super) fn divider(&self) -> Option<u64> {
        self.divider
    }

    pub(super) fn heard(&mut self, lines: &[ChatLine], looking: bool) {
        if looking {
            self.read = newest(lines);
            return;
        }
        let marks_what_was_read = match (self.divider, self.read) {
            (Some(divider), Some(read)) => divider <= read,
            (Some(_), None) => false,
            (None, _) => true,
        };
        if marks_what_was_read {
            if let Some(first) = self.news(lines).last() {
                self.divider = Some(first.number);
            }
        }
    }

    pub(super) fn sent(&mut self, lines: &[ChatLine]) {
        *self = Self::all_of(lines);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        super::lines::tests::{line, note, said},
        *,
    };

    fn chat(lines: &[(u64, bool)]) -> Vec<ChatLine> {
        lines
            .iter()
            .map(|(number, mine)| line(*number, *number as i64, said("Fox", *mine)))
            .collect()
    }

    #[test]
    fn what_comes_while_looking_is_read_at_once() {
        let mut lines = chat(&[(0, false)]);
        let mut reading = Reading::all_of(&lines);
        lines.extend(chat(&[(1, false), (2, false)]));
        reading.heard(&lines, true);
        assert_eq!((reading.unread(&lines), reading.divider()), (0, None));
    }

    #[test]
    fn what_comes_while_not_looking_is_counted_and_stands_under_a_divider() {
        let mut lines = chat(&[(0, false)]);
        let mut reading = Reading::all_of(&lines);
        lines.extend(chat(&[(1, false)]));
        reading.heard(&lines, false);
        lines.extend(chat(&[(2, false)]));
        reading.heard(&lines, false);
        assert_eq!((reading.unread(&lines), reading.divider()), (2, Some(1)));
    }

    #[test]
    fn notes_and_ones_own_lines_are_not_news() {
        let mut lines = chat(&[(0, false)]);
        let mut reading = Reading::all_of(&lines);
        lines.push(line(1, 1, note()));
        lines.extend(chat(&[(2, true)]));
        reading.heard(&lines, false);
        assert_eq!((reading.unread(&lines), reading.divider()), (0, None));
        lines.extend(chat(&[(3, false)]));
        reading.heard(&lines, false);
        assert_eq!((reading.unread(&lines), reading.divider()), (1, Some(3)));
    }

    #[test]
    fn the_divider_stays_where_reading_stopped_once_the_news_is_seen() {
        let mut lines = chat(&[(0, false)]);
        let mut reading = Reading::all_of(&lines);
        lines.extend(chat(&[(1, false)]));
        reading.heard(&lines, false);
        reading.heard(&lines, true);
        assert_eq!((reading.unread(&lines), reading.divider()), (0, Some(1)));
        lines.extend(chat(&[(2, false)]));
        reading.heard(&lines, true);
        assert_eq!((reading.unread(&lines), reading.divider()), (0, Some(1)));
    }

    #[test]
    fn the_divider_moves_to_the_next_news_after_the_last_was_seen() {
        let mut lines = chat(&[(0, false), (1, false)]);
        let mut reading = Reading::all_of(&chat(&[(0, false)]));
        reading.heard(&lines, false);
        reading.heard(&lines, true);
        lines.extend(chat(&[(2, false), (3, false)]));
        reading.heard(&lines, false);
        assert_eq!((reading.unread(&lines), reading.divider()), (2, Some(2)));
    }

    #[test]
    fn sending_a_message_takes_the_divider_away() {
        let mut lines = chat(&[(0, false), (1, false)]);
        let mut reading = Reading::all_of(&chat(&[(0, false)]));
        reading.heard(&lines, false);
        lines.extend(chat(&[(2, true)]));
        reading.sent(&lines);
        assert_eq!((reading.unread(&lines), reading.divider()), (0, None));
    }

    #[test]
    fn a_chat_never_looked_at_is_all_news() {
        let lines = chat(&[(0, false), (1, false)]);
        let mut reading = Reading::default();
        reading.heard(&lines, false);
        assert_eq!((reading.unread(&lines), reading.divider()), (2, Some(0)));
    }
}
