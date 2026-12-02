//! How the session columns share the window: side by side while each fits
//! its useful minimum, stacked below that (section 9.2 of
//! `docs/ux/avaliacao-ux-ui.md`).

use crate::style;

/// Useful minimum width of SFTP, VNC and SSH: the 800x600 checkout screen
/// at 0.6, a file name with its size, about 38 terminal columns.
pub const COLUMN_MIN: [f32; 3] = [260.0, 480.0, 320.0];
/// Stacked height of SFTP and SSH before the user drags it.
pub const ROW_DEFAULT: [f32; 3] = [340.0, 0.0, 320.0];
pub const ROW_MIN: f32 = 200.0;
pub const ROW_MAX: f32 = 1200.0;
/// Back side by side only with this much to spare, so a window dragged
/// across the limit does not flicker between the two modes.
pub const STACK_SLACK: f32 = 48.0;
const DIVIDER: f32 = 1.0;

/// The columns of a session, by position SFTP, VNC, SSH.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Columns {
    pub present: [bool; 3],
    pub minimized: [bool; 3],
}

impl Columns {
    fn visible(&self) -> impl Iterator<Item = usize> + '_ {
        (0..3).filter(|&position| self.present[position] && !self.minimized[position])
    }

    /// The column that takes what is left: VNC, else the last one shown.
    pub fn grow(&self) -> Option<usize> {
        let visible: Vec<usize> = self.visible().collect();
        if visible.contains(&1) { Some(1) } else { visible.last().copied() }
    }

    /// Width all columns need side by side: their minimums, the dividers
    /// and the minimized strips.
    pub fn need(&self) -> f32 {
        let visible: Vec<usize> = self.visible().collect();
        let strips = (0..3).filter(|&position| self.present[position] && self.minimized[position]).count();
        visible.iter().map(|&position| COLUMN_MIN[position]).sum::<f32>()
            + visible.len().saturating_sub(1) as f32 * DIVIDER
            + strips as f32 * (style::COLUMN_MINIMIZED + DIVIDER)
    }

    /// Whether the columns stack in `width`, given whether they were
    /// stacked in the last frame.
    pub fn stacked(&self, width: f32, was_stacked: bool) -> bool {
        let need = self.need();
        if was_stacked { width < need + STACK_SLACK } else { width < need }
    }

    /// Side by side, the stored width of SFTP and then SSH where it fits,
    /// without taking the minimum of the others; the growing column gets
    /// the rest. Zero for a column not shown.
    pub fn widths(&self, width: f32, stored: [f32; 3]) -> [f32; 3] {
        let Some(grow) = self.grow() else { return [0.0; 3] };
        let visible: Vec<usize> = self.visible().collect();
        let fixed: Vec<usize> =
            [0, 2].into_iter().filter(|position| visible.contains(position) && *position != grow).collect();
        let others = self.need() - visible.iter().map(|&position| COLUMN_MIN[position]).sum::<f32>();
        let base = others + COLUMN_MIN[grow];
        let mut out = [0.0; 3];
        for (index, &position) in fixed.iter().enumerate() {
            let rest: f32 = fixed[index + 1..].iter().map(|&later| COLUMN_MIN[later]).sum();
            let used: f32 = out.iter().sum();
            out[position] = stored[position].min(width - base - used - rest).max(COLUMN_MIN[position]);
        }
        out[grow] = width - others - out.iter().sum::<f32>();
        out
    }

    /// Stacked heights, by position. SFTP and SSH keep their stored height
    /// (the default until dragged) within `ROW_MIN..=ROW_MAX`; VNC shows the
    /// remote screen at the full width under its bar, no taller than the
    /// view; the last column shown, unless it is VNC, fills what is left of
    /// the view. The stack scrolls when it is taller than the view, as
    /// `layoutColumns` of the mockup. `aspect` is height over width of the
    /// remote screen. Zero for a column not shown.
    pub fn heights(&self, width: f32, view: f32, aspect: f32, stored: [f32; 3]) -> [f32; 3] {
        let visible: Vec<usize> = self.visible().collect();
        let mut out = [0.0; 3];
        for &position in &visible {
            out[position] = if position == 1 {
                (width * aspect + style::COLUMN_BAR_HEIGHT).round().min(view)
            } else {
                let size = if stored[position] > 0.0 { stored[position] } else { ROW_DEFAULT[position] };
                size.clamp(ROW_MIN, ROW_MAX)
            };
        }
        if let Some(&last) = visible.last()
            && last != 1
        {
            let strips =
                (0..3).filter(|&position| self.present[position] && self.minimized[position]).count();
            let parts = visible.len() + strips;
            let used = out.iter().sum::<f32>()
                + strips as f32 * style::COLUMN_MINIMIZED
                + parts.saturating_sub(1) as f32 * DIVIDER;
            out[last] += (view - used).max(0.0);
        }
        out
    }
}

/// `toggleMax` of the mockup: maximizing a column minimizes the others
/// and keeps what was minimized before; maximizing it again puts that
/// back. `maximized` holds the column and that earlier state.
pub fn toggle_maximized(
    minimized: [bool; 3],
    maximized: &mut Option<(usize, [bool; 3])>,
    column: usize,
) -> [bool; 3] {
    match *maximized {
        Some((current, before)) if current == column => {
            *maximized = None;
            before
        }
        _ => {
            let before = maximized.map_or(minimized, |(_, before)| before);
            *maximized = Some((column, before));
            std::array::from_fn(|position| position != column)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const THREE: Columns = Columns { present: [true; 3], minimized: [false; 3] };
    /// VNC and SSH, with the SFTP column minimized to its strip.
    const TWO: Columns = Columns { present: [true; 3], minimized: [true, false, false] };
    const STORED: [f32; 3] = [280.0, 0.0, 420.0];
    /// The catalog sidebar, open, takes 232 px from the window.
    const SIDEBAR: f32 = 232.0;

    #[test]
    fn mode_and_widths_follow_the_measured_table() {
        // (window, sidebar open, columns, stacked, widths side by side)
        let rows: [(f32, bool, Columns, bool, [f32; 3]); 14] = [
            (1440.0, false, THREE, false, [280.0, 738.0, 420.0]),
            (1440.0, true, THREE, false, [280.0, 506.0, 420.0]),
            (1280.0, false, THREE, false, [280.0, 578.0, 420.0]),
            (1280.0, true, THREE, true, [0.0; 3]),
            (1100.0, false, THREE, false, [280.0, 480.0, 338.0]),
            (1100.0, true, THREE, true, [0.0; 3]),
            (1024.0, false, THREE, true, [0.0; 3]),
            (1024.0, true, THREE, true, [0.0; 3]),
            (800.0, false, THREE, true, [0.0; 3]),
            (1440.0, false, TWO, false, [0.0, 990.0, 420.0]),
            (1440.0, true, TWO, false, [0.0, 758.0, 420.0]),
            (1280.0, false, TWO, false, [0.0, 830.0, 420.0]),
            (1024.0, false, TWO, false, [0.0, 574.0, 420.0]),
            (1024.0, true, TWO, true, [0.0; 3]),
        ];
        for (window, sidebar, columns, stacked, widths) in rows {
            let width = if sidebar { window - SIDEBAR } else { window };
            assert_eq!(columns.stacked(width, false), stacked, "{window} {sidebar} {columns:?}");
            if !stacked {
                assert_eq!(columns.widths(width, STORED), widths, "{window} {sidebar} {columns:?}");
            }
        }
        assert!(THREE.stacked(800.0 - SIDEBAR, false));
        // 868 px holds VNC and SSH side by side (830), but a session that
        // was already stacked keeps stacked until 878, as the table shows.
        assert!(!TWO.stacked(1100.0 - SIDEBAR, false));
        assert!(TWO.stacked(1100.0 - SIDEBAR, true));
    }

    #[test]
    fn stacking_has_slack() {
        let mut stacked = false;
        for (width, expected) in [(1100.0, false), (1050.0, true), (1080.0, true), (1110.0, false)] {
            stacked = THREE.stacked(width, stacked);
            assert_eq!(stacked, expected, "{width}");
        }
    }

    #[test]
    fn without_vnc_the_last_column_grows() {
        let columns = Columns { present: [true, false, true], minimized: [false; 3] };
        assert_eq!(columns.grow(), Some(2));
        assert_eq!(columns.widths(1000.0, STORED), [280.0, 0.0, 719.0]);
        let hidden = Columns { present: [true; 3], minimized: [true; 3] };
        assert_eq!(hidden.grow(), None);
        assert_eq!(hidden.widths(1000.0, STORED), [0.0; 3]);
    }

    #[test]
    fn stacked_the_screen_takes_the_view_and_the_stack_scrolls() {
        // 1050x900 in the mockup: a view of 800 under the session header.
        assert_eq!(THREE.heights(1050.0, 800.0, 0.75, [0.0; 3]), [340.0, 800.0, 320.0]);
        assert_eq!(THREE.heights(600.0, 800.0, 0.75, [500.0, 0.0, 100.0]), [500.0, 482.0, 200.0]);
        let no_vnc = Columns { present: [true, false, true], minimized: [false; 3] };
        assert_eq!(no_vnc.heights(600.0, 900.0, 0.75, [0.0; 3]), [340.0, 0.0, 559.0]);
        let sftp_strip = Columns { present: [true; 3], minimized: [true, false, false] };
        assert_eq!(sftp_strip.heights(1050.0, 800.0, 0.75, [0.0; 3]), [0.0, 800.0, 320.0]);
    }

    #[test]
    fn maximizing_minimizes_the_others_and_restoring_brings_back_the_layout() {
        let mut maximized = None;
        let before = [true, false, false];
        let shown = toggle_maximized(before, &mut maximized, 2);
        assert_eq!(shown, [true, true, false]);
        // Maximizing another column keeps the layout from before the first.
        let shown = toggle_maximized(shown, &mut maximized, 1);
        assert_eq!(shown, [true, false, true]);
        assert_eq!(toggle_maximized(shown, &mut maximized, 1), before);
        assert_eq!(maximized, None);
    }
}
