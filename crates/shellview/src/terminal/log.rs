//! Session log of a terminal tab as plain text: escape sequences and colors
//! are dropped, and a line redrawn after CR keeps only its last version.

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use alacritty_terminal::vte::{Parser, Perform};

use crate::i18n::t;

pub struct SessionLog {
    path: PathBuf,
    file: BufWriter<File>,
    parser: Parser,
    text: PlainText,
}

impl SessionLog {
    /// Creates `<dir>/<name>-<UTC date>.log`, with a header line.
    pub fn create(dir: &Path, name: &str, now: SystemTime) -> io::Result<Self> {
        std::fs::create_dir_all(dir)?;
        let safe: String =
            name.chars().map(|c| if c.is_alphanumeric() || "-_.".contains(c) { c } else { '_' }).collect();
        let stamp = utc(now);
        let file_stamp: String = stamp.chars().filter(char::is_ascii_digit).collect();
        let path = dir.join(format!("{safe}-{}-{}.log", &file_stamp[..8], &file_stamp[8..]));
        let mut file = BufWriter::new(File::options().create(true).append(true).open(&path)?);
        writeln!(file, "{}", t!("terminal-log-header", name = name, stamp = stamp))?;
        file.flush()?;
        Ok(Self { path, file, parser: Parser::new(), text: PlainText::default() })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn write(&mut self, output: &[u8]) -> io::Result<()> {
        self.parser.advance(&mut self.text, output);
        self.file.write_all(self.text.finished.as_bytes())?;
        self.text.finished.clear();
        self.file.flush()
    }

    /// Writes the line still being typed and closes the file.
    pub fn finish(mut self) -> io::Result<()> {
        if !self.text.line.is_empty() {
            writeln!(self.file, "{}", self.text.line)?;
        }
        self.file.flush()
    }
}

#[derive(Default)]
struct PlainText {
    line: String,
    finished: String,
    /// After a CR, the next character starts the line over.
    returned: bool,
}

impl Perform for PlainText {
    fn print(&mut self, c: char) {
        if std::mem::take(&mut self.returned) {
            self.line.clear();
        }
        self.line.push(c);
    }

    fn execute(&mut self, byte: u8) {
        match byte {
            b'\n' => {
                self.finished.push_str(&self.line);
                self.finished.push('\n');
                self.line.clear();
                self.returned = false;
            }
            b'\r' => self.returned = true,
            b'\t' => self.line.push('\t'),
            0x08 => {
                self.line.pop();
            }
            _ => {}
        }
    }
}

/// `YYYY-MM-DD HH:MM:SS` in UTC, without a date library.
pub fn utc(time: SystemTime) -> String {
    let seconds = time.duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs());
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    // Howard Hinnant's days-to-civil algorithm.
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}", rest / 3600, rest % 3600 / 60, rest % 60)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn formats_utc_dates() {
        assert_eq!(utc(UNIX_EPOCH), "1970-01-01 00:00:00");
        assert_eq!(utc(UNIX_EPOCH + Duration::from_secs(1_795_341_845)), "2026-11-22 10:04:05");
        assert_eq!(utc(UNIX_EPOCH + Duration::from_secs(951_782_400)), "2000-02-29 00:00:00");
    }

    #[test]
    fn keeps_text_and_drops_escape_sequences() {
        let dir = std::env::temp_dir().join(format!("shellview-log-{}", std::process::id()));
        let now = UNIX_EPOCH + Duration::from_secs(1_795_341_845);
        let mut log = SessionLog::create(&dir, "Estação 117/aba 1", now).unwrap();
        let path = log.path().to_path_buf();
        assert_eq!(path.file_name().unwrap(), "Estação_117_aba_1-20261122-100405.log");
        log.write(b"\x1b]0;root@ops\x07\x1b[01;32mroot@ops\x1b[0m:~# ls\r\n").unwrap();
        log.write(b"a.txt  b\xc3\xa7.txt\r\n10%\r50%\r100%\r\n").unwrap();
        log.write(b"root@ops:~# exiz\x08t").unwrap();
        log.finish().unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(
            text,
            "# ShellView: Estação 117/aba 1, início 2026-11-22 10:04:05 UTC\n\
             root@ops:~# ls\na.txt  bç.txt\n100%\nroot@ops:~# exit\n"
        );
    }
}
