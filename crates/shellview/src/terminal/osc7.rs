//! Reads the working directory a shell reports with OSC 7
//! (`ESC ] 7 ; file://host/path BEL`), which the terminal emulator ignores.

/// Longer OSC strings are not a working directory and are dropped.
const MAX_LEN: usize = 4096;

#[derive(Default)]
enum State {
    #[default]
    Ground,
    Escape,
    Osc,
    /// ESC inside an OSC: `\` ends it, anything else aborts it.
    OscEscape,
}

/// Follows the output stream across reads, so a sequence split between two
/// reads is still found.
#[derive(Default)]
pub struct Osc7Scanner {
    state: State,
    buffer: Vec<u8>,
}

impl Osc7Scanner {
    /// The last directory reported in `bytes`, if any.
    pub fn feed(&mut self, bytes: &[u8]) -> Option<String> {
        let mut found = None;
        for &byte in bytes {
            self.state = match (&self.state, byte) {
                (State::Ground, 0x1b) => State::Escape,
                (State::Ground, _) => State::Ground,
                (State::Escape | State::OscEscape, b']') => {
                    self.buffer.clear();
                    State::Osc
                }
                (State::Escape | State::OscEscape, 0x1b) => State::Escape,
                (State::OscEscape, b'\\') | (State::Osc, 0x07) => {
                    found = parse(&self.buffer).or(found);
                    State::Ground
                }
                (State::Escape | State::OscEscape, _) => State::Ground,
                (State::Osc, 0x1b) => State::OscEscape,
                // CAN and SUB cancel the sequence.
                (State::Osc, 0x18 | 0x1a) => State::Ground,
                (State::Osc, _) if self.buffer.len() < MAX_LEN => {
                    self.buffer.push(byte);
                    State::Osc
                }
                (State::Osc, _) => State::Ground,
            };
        }
        found
    }
}

/// The percent-decoded path of `7;file://host/path`; the host is not
/// checked, since it is the remote machine's own name.
fn parse(osc: &[u8]) -> Option<String> {
    let url = osc.strip_prefix(b"7;")?.strip_prefix(b"file://")?;
    let path = &url[url.iter().position(|&byte| byte == b'/')?..];
    let mut decoded = Vec::with_capacity(path.len());
    let mut rest = path;
    while let Some((&byte, tail)) = rest.split_first() {
        let hex = |digit: u8| (digit as char).to_digit(16);
        match (byte, tail) {
            (b'%', [high, low, after @ ..]) if hex(*high).is_some() && hex(*low).is_some() => {
                decoded.push((hex(*high)? * 16 + hex(*low)?) as u8);
                rest = after;
            }
            _ => {
                decoded.push(byte);
                rest = tail;
            }
        }
    }
    Some(String::from_utf8_lossy(&decoded).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_bel_and_st_terminated_sequences() {
        let mut scanner = Osc7Scanner::default();
        assert_eq!(scanner.feed(b"\x1b]7;file://pdv117/root\x07$ ").as_deref(), Some("/root"));
        assert_eq!(scanner.feed(b"\x1b]7;file://pdv117/var/log\x1b\\").as_deref(), Some("/var/log"));
    }

    #[test]
    fn decodes_percent_escapes_and_utf8() {
        let mut scanner = Osc7Scanner::default();
        let found = scanner.feed(b"\x1b]7;file://h/home/caixa/Relat%C3%B3rios%20de%20venda\x07");
        assert_eq!(found.as_deref(), Some("/home/caixa/Relatórios de venda"));
    }

    #[test]
    fn follows_a_sequence_split_between_reads() {
        let mut scanner = Osc7Scanner::default();
        assert_eq!(scanner.feed(b"ls\r\n\x1b]7;fi"), None);
        assert_eq!(scanner.feed(b"le://h/tmp\x1b"), None);
        assert_eq!(scanner.feed(b"\\").as_deref(), Some("/tmp"));
    }

    #[test]
    fn keeps_the_last_directory_of_a_read() {
        let mut scanner = Osc7Scanner::default();
        let found = scanner.feed(b"\x1b]7;file://h/a\x07\x1b]7;file://h/b\x07");
        assert_eq!(found.as_deref(), Some("/b"));
    }

    #[test]
    fn ignores_titles_other_urls_and_aborted_sequences() {
        let mut scanner = Osc7Scanner::default();
        assert_eq!(scanner.feed(b"\x1b]0;root@pdv117: ~\x07"), None);
        assert_eq!(scanner.feed(b"\x1b]7;http://h/x\x07"), None);
        assert_eq!(scanner.feed(b"\x1b]7;file://h/x\x18\x07"), None);
        assert_eq!(scanner.feed(b"\x1b]7;file://h/x\x1b[0m\x07"), None);
        // An ESC that aborts one OSC may start the next.
        assert_eq!(scanner.feed(b"\x1b]7;file://h/x\x1b\x1b]7;file://h/y\x07").as_deref(), Some("/y"));
    }

    #[test]
    fn drops_overlong_strings() {
        let mut scanner = Osc7Scanner::default();
        let mut long = b"\x1b]7;file://h/".to_vec();
        long.extend(std::iter::repeat_n(b'a', MAX_LEN));
        long.push(0x07);
        assert_eq!(scanner.feed(&long), None);
        assert_eq!(scanner.feed(b"\x1b]7;file://h/ok\x07").as_deref(), Some("/ok"));
    }
}
