//! Line icons of the mockup (`ICONS` in docs/mockup/shellview.html), kept
//! as their SVG shapes in a box of 24 and drawn as egui shapes with round
//! caps, so no icon font ships with the app (docs/ux/avaliacao-ux-ui.md,
//! 5.5).

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};

use crate::style;

/// One meaning per icon; alone only on universal actions (close, add,
/// minimize, refresh, up, search), with a label everywhere else.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the full set of the mockup; phases R1 to R6 draw the rest")
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Search,
    Star,
    Folder,
    FolderOpen,
    File,
    Clock,
    All,
    Users,
    Wall,
    Open,
    Activity,
    Import,
    Export,
    Shield,
    Ratio,
    Grid,
    List,
    Zap,
    Plus,
    Minus,
    Monitor,
    Terminal,
    Settings,
    Sliders,
    X,
    Right,
    Down,
    Upload,
    Download,
    Refresh,
    Up,
    ArrowDown,
    Keyboard,
    Clipboard,
    Full,
    FullExit,
    Maximize,
    Lock,
    Eye,
    Edit,
    Trash,
    Copy,
    Key,
    Log,
    Alert,
    Check,
    Home,
    Sidebar,
    Link,
    More,
    Command,
    Many,
    Camera,
    Minimize,
    Route,
    Info,
    Move,
    Square,
    External,
    Plug,
}

/// SVG elements in the coordinates of the 24 box.
enum Part {
    Path(&'static str),
    /// cx, cy, r.
    Circle([f32; 3]),
    /// x, y, width, height, corner radius.
    Rect([f32; 5]),
    /// x, y pairs.
    Polyline(&'static [f32]),
    Polygon(&'static [f32]),
}

impl Icon {
    fn parts(self) -> &'static [Part] {
        match self {
            Icon::Search => &[Part::Circle([11.0, 11.0, 7.0]), Part::Path("m20 20-3.5-3.5")],
            Icon::Star => &[Part::Polygon(&[
                12.0, 3.0, 14.8, 8.8, 21.0, 9.6, 16.5, 14.0, 17.6, 20.2, 12.0, 17.2, 6.4, 20.2, 7.5, 14.0,
                3.0, 9.6, 9.2, 8.8,
            ])],
            Icon::Folder => {
                &[Part::Path("M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z")]
            }
            // An open folder: where something is kept on this machine.
            Icon::FolderOpen => &[Part::Path(
                "M6 14l1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2",
            )],
            Icon::File => &[
                Part::Path("M14 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9z"),
                Part::Path("M14 3v6h6"),
            ],
            Icon::Clock => &[Part::Circle([12.0, 12.0, 9.0]), Part::Path("M12 7v5l3 2")],
            Icon::All => &[Part::Path("M4 6h16M4 12h16M4 18h16"), Part::Path("M8 4v4M14 10v4M10 16v4")],
            Icon::Users => &[
                Part::Circle([9.0, 8.0, 3.5]),
                Part::Path("M2.5 20a6.5 6.5 0 0 1 13 0"),
                Part::Path("M16 4.5a3.5 3.5 0 0 1 0 7M18 14.5a6.5 6.5 0 0 1 3.5 5.5"),
            ],
            Icon::Wall => &[Part::Rect([2.0, 3.0, 20.0, 15.0, 1.0]), Part::Path("M12 3v15M2 10.5h20M8 21h8")],
            Icon::Open => &[
                Part::Path("M15 3h4a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-4"),
                Part::Path("m10 17 5-5-5-5M15 12H3"),
            ],
            Icon::Activity => &[Part::Path("M3 12h4l3 8 4-16 3 8h4")],
            Icon::Import => &[
                Part::Path("M12 3v12M7 10l5 5 5-5"),
                Part::Path("M4 15v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4"),
            ],
            Icon::Export => {
                &[Part::Path("M12 15V3M7 8l5-5 5 5"), Part::Path("M4 15v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4")]
            }
            Icon::Shield => &[Part::Path("M12 3 4 6v6c0 5 3.5 8 8 9 4.5-1 8-4 8-9V6z")],
            Icon::Ratio => &[Part::Rect([3.0, 5.0, 18.0, 14.0, 1.0]), Part::Rect([8.0, 9.0, 8.0, 6.0, 0.0])],
            Icon::Grid => &[
                Part::Rect([3.0, 3.0, 7.0, 7.0, 1.0]),
                Part::Rect([14.0, 3.0, 7.0, 7.0, 1.0]),
                Part::Rect([3.0, 14.0, 7.0, 7.0, 1.0]),
                Part::Rect([14.0, 14.0, 7.0, 7.0, 1.0]),
            ],
            Icon::List => &[Part::Path("M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01")],
            Icon::Zap => &[Part::Polygon(&[
                13.0, 2.0, 4.0, 14.0, 12.0, 14.0, 11.0, 22.0, 20.0, 10.0, 12.0, 10.0, 13.0, 2.0,
            ])],
            Icon::Plus => &[Part::Path("M12 5v14M5 12h14")],
            Icon::Minus => &[Part::Path("M5 12h14")],
            Icon::Monitor => &[Part::Rect([2.0, 3.0, 20.0, 14.0, 2.0]), Part::Path("M8 21h8M12 17v4")],
            Icon::Terminal => &[Part::Polyline(&[4.0, 17.0, 10.0, 11.0, 4.0, 5.0]), Part::Path("M12 19h8")],
            // A gear of eight teeth around the axle.
            Icon::Settings => &[
                Part::Polygon(&[
                    10.21, 4.82, 10.61, 2.1, 13.39, 2.1, 13.79, 4.82, 15.81, 5.66, 18.02, 4.01, 19.99, 5.98,
                    18.34, 8.19, 19.18, 10.21, 21.9, 10.61, 21.9, 13.39, 19.18, 13.79, 18.34, 15.81, 19.99,
                    18.02, 18.02, 19.99, 15.81, 18.34, 13.79, 19.18, 13.39, 21.9, 10.61, 21.9, 10.21, 19.18,
                    8.19, 18.34, 5.98, 19.99, 4.01, 18.02, 5.66, 15.81, 4.82, 13.79, 2.1, 13.39, 2.1, 10.61,
                    4.82, 10.21, 5.66, 8.19, 4.01, 5.98, 5.98, 4.01, 8.19, 5.66,
                ]),
                Part::Circle([12.0, 12.0, 3.0]),
            ],
            Icon::Sliders => {
                &[Part::Path("M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M1 14h6M9 8h6M17 16h6")]
            }
            Icon::X => &[Part::Path("M18 6 6 18M6 6l12 12")],
            Icon::Right => &[Part::Path("m9 18 6-6-6-6")],
            Icon::Down => &[Part::Path("m6 9 6 6 6-6")],
            Icon::Upload => &[Part::Path("M12 15V3M7 8l5-5 5 5M5 21h14")],
            Icon::Download => &[Part::Path("M12 3v12M7 10l5 5 5-5M5 21h14")],
            Icon::Refresh => &[Part::Path("M21 12a9 9 0 1 1-3-6.7L21 8"), Part::Path("M21 3v5h-5")],
            Icon::Up => &[Part::Path("M12 19V5M5 12l7-7 7 7")],
            Icon::ArrowDown => &[Part::Path("M12 5v14M5 12l7 7 7-7")],
            Icon::Keyboard => &[
                Part::Rect([2.0, 6.0, 20.0, 12.0, 2.0]),
                Part::Path("M6 10h.01M10 10h.01M14 10h.01M18 10h.01M7 14h10"),
            ],
            Icon::Clipboard => &[
                Part::Rect([8.0, 2.0, 8.0, 4.0, 1.0]),
                Part::Path("M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"),
            ],
            Icon::Full => &[Part::Path(
                "M8 3H5a2 2 0 0 0-2 2v3M21 8V5a2 2 0 0 0-2-2h-3M16 21h3a2 2 0 0 0 2-2v-3M3 16v3a2 2 0 0 0 2 2h3",
            )],
            Icon::FullExit => &[Part::Path(
                "M8 3v3a2 2 0 0 1-2 2H3M21 8h-3a2 2 0 0 1-2-2V3M3 16h3a2 2 0 0 1 2 2v3M16 21v-3a2 2 0 0 1 2-2h3",
            )],
            Icon::Maximize => &[Part::Path("M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7")],
            Icon::Lock => &[Part::Rect([4.0, 11.0, 16.0, 10.0, 2.0]), Part::Path("M8 11V7a4 4 0 0 1 8 0v4")],
            Icon::Eye => {
                &[Part::Path("M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z"), Part::Circle([12.0, 12.0, 3.0])]
            }
            Icon::Edit => &[Part::Path("M12 20h9"), Part::Path("M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z")],
            Icon::Trash => &[Part::Path("M3 6h18M8 6V4h8v2M19 6l-1 14H6L5 6")],
            Icon::Copy => &[
                Part::Rect([9.0, 9.0, 12.0, 12.0, 2.0]),
                Part::Path("M5 15H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v1"),
            ],
            Icon::Key => &[Part::Circle([7.5, 15.5, 4.5]), Part::Path("M10.7 12.3 21 2M17 6l3 3")],
            Icon::Log => &[
                Part::Path("M14 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9z"),
                Part::Path("M14 3v6h6M8 13h8M8 17h5"),
            ],
            Icon::Alert => &[
                Part::Path("M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z"),
                Part::Path("M12 9v4M12 17h.01"),
            ],
            Icon::Check => &[Part::Path("M20 6 9 17l-5-5")],
            Icon::Home => &[Part::Path("M3 10 12 3l9 7v10a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z")],
            Icon::Sidebar => &[Part::Rect([3.0, 3.0, 18.0, 18.0, 2.0]), Part::Path("M9 3v18")],
            Icon::Link => &[
                Part::Path("M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-1.7 1.7"),
                Part::Path("M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.7-1.7"),
            ],
            Icon::More => &[
                Part::Circle([5.0, 12.0, 1.0]),
                Part::Circle([12.0, 12.0, 1.0]),
                Part::Circle([19.0, 12.0, 1.0]),
            ],
            Icon::Command => {
                &[Part::Path("M9 6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3z")]
            }
            Icon::Many => &[
                Part::Rect([2.0, 4.0, 13.0, 10.0, 2.0]),
                Part::Path("M9 18h11a2 2 0 0 0 2-2V8"),
                Part::Path("m5 8 2 2-2 2"),
            ],
            Icon::Camera => &[
                Part::Path(
                    "M4 7h3l2-3h6l2 3h3a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V8a1 1 0 0 1 1-1z",
                ),
                Part::Circle([12.0, 13.0, 4.0]),
            ],
            Icon::Minimize => &[Part::Path("M4 14h6v6M20 10h-6V4M14 10l7-7M3 21l7-7")],
            Icon::Route => &[
                Part::Circle([6.0, 19.0, 2.0]),
                Part::Circle([18.0, 5.0, 2.0]),
                Part::Path("M8 19h6a3 3 0 0 0 3-3V8"),
                Part::Path("M16 5h-6a3 3 0 0 0-3 3v9"),
            ],
            Icon::Info => &[Part::Circle([12.0, 12.0, 9.0]), Part::Path("M12 11v5M12 8h.01")],
            Icon::Move => {
                &[Part::Path("M5 9l-3 3 3 3M9 5l3-3 3 3M15 19l-3 3-3-3M19 9l3 3-3 3M2 12h20M12 2v20")]
            }
            Icon::Square => &[Part::Rect([4.0, 4.0, 16.0, 16.0, 2.0])],
            Icon::External => &[
                Part::Path("M14 4h6v6"),
                Part::Path("M20 4 10 14"),
                Part::Path("M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"),
            ],
            Icon::Plug => &[Part::Path("M9 2v6M15 2v6M6 8h12v4a6 6 0 0 1-12 0z"), Part::Path("M12 18v4")],
        }
    }
}

/// Draws `icon` scaled from its 24 box into the square centered in `rect`.
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let size = rect.width().min(rect.height());
    let scale = size / 24.0;
    let origin = rect.center() - Vec2::splat(size / 2.0);
    let to_screen = |p: Pos2| origin + p.to_vec2() * scale;
    let stroke = Stroke::new(style::ICON_STROKE * scale, color);
    for part in icon.parts() {
        for (points, closed) in outlines(part) {
            let points: Vec<Pos2> = points.into_iter().map(to_screen).collect();
            painter.extend(stroked(points, closed, stroke));
        }
    }
}

/// `icon` with its closed outlines filled, as `fill: currentColor` on the
/// favorite star. The fill fans out from the center of each outline, so it
/// suits shapes that see their own center, as the star does.
pub fn paint_filled(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let size = rect.width().min(rect.height());
    let scale = size / 24.0;
    let origin = rect.center() - Vec2::splat(size / 2.0);
    for part in icon.parts() {
        for (points, closed) in outlines(part) {
            if !closed || points.len() < 3 {
                continue;
            }
            let points: Vec<Pos2> = points.into_iter().map(|p| origin + p.to_vec2() * scale).collect();
            let center = points.iter().fold(Vec2::ZERO, |sum, p| sum + p.to_vec2()) / points.len() as f32;
            let mut mesh = eframe::egui::Mesh::default();
            mesh.colored_vertex(center.to_pos2(), color);
            for point in &points {
                mesh.colored_vertex(*point, color);
            }
            let count = points.len() as u32;
            for index in 0..count {
                mesh.add_triangle(0, 1 + index, 1 + (index + 1) % count);
            }
            painter.add(Shape::mesh(mesh));
        }
    }
    paint(painter, rect, icon, color);
}

/// The letters of the "shellview" logotype that are drawn as lines
/// (docs/marca), in its box of 77 by 16, curves flattened.
pub fn wordmark_lines() -> Vec<Vec<Pos2>> {
    const LINES: &str = "M6 7H3A2 2 0 0 0 3 11H4A2 2 0 0 1 4 15H1M10 0V16M10 10A3 3 0 0 1 16 10V16M20 11H28A4 4 0 1 0 24 15M32 0V16M36 0V16M50 6V16M54 11H62A4 4 0 1 0 58 15";
    parse_path(LINES).into_iter().map(|(points, _)| points).collect()
}

/// A polyline with the round caps and joins of `stroke-linecap: round`;
/// a segment of no length, like `h.01`, becomes a dot.
fn stroked(points: Vec<Pos2>, closed: bool, stroke: Stroke) -> Vec<Shape> {
    let radius = stroke.width / 2.0;
    let dot = |center| Shape::circle_filled(center, radius, stroke.color);
    let length: f32 = points.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    if length < stroke.width / 4.0 {
        return points.first().map(|&p| vec![dot(p)]).unwrap_or_default();
    }
    let mut shapes: Vec<Shape> = points.iter().map(|&p| dot(p)).collect();
    shapes.push(if closed { Shape::closed_line(points, stroke) } else { Shape::line(points, stroke) });
    shapes
}

/// Corners of `Part` outlines, curves flattened; `true` when closed.
fn outlines(part: &Part) -> Vec<(Vec<Pos2>, bool)> {
    match part {
        Part::Path(data) => parse_path(data),
        Part::Circle([cx, cy, r]) => vec![(ellipse_points(pos2(*cx, *cy), *r), true)],
        Part::Rect([x, y, w, h, r]) => {
            vec![(rounded_rect(Rect::from_min_size(pos2(*x, *y), vec2(*w, *h)), *r), true)]
        }
        Part::Polyline(coords) => vec![(pairs(coords), false)],
        Part::Polygon(coords) => vec![(pairs(coords), true)],
    }
}

fn pairs(coords: &[f32]) -> Vec<Pos2> {
    coords.as_chunks::<2>().0.iter().map(|&[x, y]| pos2(x, y)).collect()
}

const ARC_STEPS_PER_TURN: f32 = 32.0;

fn ellipse_points(center: Pos2, radius: f32) -> Vec<Pos2> {
    let steps = ARC_STEPS_PER_TURN as usize;
    (0..steps)
        .map(|i| {
            let angle = i as f32 / steps as f32 * std::f32::consts::TAU;
            center + radius * vec2(angle.cos(), angle.sin())
        })
        .collect()
}

pub(crate) fn rounded_rect(rect: Rect, radius: f32) -> Vec<Pos2> {
    let radius = radius.min(rect.width() / 2.0).min(rect.height() / 2.0);
    if radius <= 0.0 {
        return vec![rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()];
    }
    let corners = [
        (pos2(rect.right() - radius, rect.top() + radius), -90.0_f32),
        (pos2(rect.right() - radius, rect.bottom() - radius), 0.0),
        (pos2(rect.left() + radius, rect.bottom() - radius), 90.0),
        (pos2(rect.left() + radius, rect.top() + radius), 180.0),
    ];
    let steps = 4;
    corners
        .iter()
        .flat_map(|&(center, start)| {
            (0..=steps).map(move |i| {
                let angle = (start + 90.0 * i as f32 / steps as f32).to_radians();
                center + radius * vec2(angle.cos(), angle.sin())
            })
        })
        .collect()
}

/// The subset of SVG path data the mockup uses: M, L, H, V, C, S, A and Z,
/// absolute and relative, with implicit repeats.
fn parse_path(data: &str) -> Vec<(Vec<Pos2>, bool)> {
    let tokens = tokenize(data);
    let mut subpaths = Vec::new();
    let mut points: Vec<Pos2> = Vec::new();
    let mut current = Pos2::ZERO;
    let mut start = Pos2::ZERO;
    let mut last_control: Option<Pos2> = None;
    let mut index = 0;
    let mut command = 'M';
    let finish = |points: &mut Vec<Pos2>, subpaths: &mut Vec<(Vec<Pos2>, bool)>, closed| {
        if !points.is_empty() {
            subpaths.push((std::mem::take(points), closed));
        }
    };
    while index < tokens.len() {
        if let Token::Command(c) = tokens[index] {
            command = c;
            index += 1;
            if c.eq_ignore_ascii_case(&'z') {
                current = start;
                finish(&mut points, &mut subpaths, true);
                last_control = None;
                continue;
            }
        }
        let relative = command.is_ascii_lowercase();
        let base = if relative { current.to_vec2() } else { Vec2::ZERO };
        let mut take = |count: usize| -> Vec<f32> {
            let values = tokens[index..index + count]
                .iter()
                .map(|token| match token {
                    Token::Number(value) => *value,
                    Token::Command(c) => panic!("icon path: number expected, found {c}"),
                })
                .collect();
            index += count;
            values
        };
        let mut control = None;
        match command.to_ascii_uppercase() {
            'M' => {
                let v = take(2);
                finish(&mut points, &mut subpaths, false);
                current = pos2(v[0], v[1]) + base;
                start = current;
                points.push(current);
                // Pairs after a moveto are linetos.
                command = if relative { 'l' } else { 'L' };
            }
            'L' => {
                let v = take(2);
                current = pos2(v[0], v[1]) + base;
                points.push(current);
            }
            'H' => {
                let v = take(1);
                current.x = v[0] + base.x;
                points.push(current);
            }
            'V' => {
                let v = take(1);
                current.y = v[0] + base.y;
                points.push(current);
            }
            'C' | 'S' => {
                let smooth = command.eq_ignore_ascii_case(&'s');
                let v = take(if smooth { 4 } else { 6 });
                let first = if smooth {
                    last_control.map_or(current, |c| current + (current - c))
                } else {
                    pos2(v[0], v[1]) + base
                };
                let rest = if smooth { &v[..] } else { &v[2..] };
                let second = pos2(rest[0], rest[1]) + base;
                let end = pos2(rest[2], rest[3]) + base;
                points.extend(cubic(current, first, second, end));
                control = Some(second);
                current = end;
            }
            'A' => {
                let v = take(7);
                let end = pos2(v[5], v[6]) + base;
                points.extend(arc(current, vec2(v[0], v[1]), v[2], v[3] != 0.0, v[4] != 0.0, end));
                current = end;
            }
            other => panic!("icon path: command {other} not supported"),
        }
        last_control = control;
    }
    finish(&mut points, &mut subpaths, false);
    subpaths
}

#[derive(Debug, Clone, Copy)]
enum Token {
    Command(char),
    Number(f32),
}

/// Numbers may touch: `-3.5-3.5`, `.5.5` and `1.5.5` are two each. Arc
/// flags may also touch the next number (`0 0 1 2-2` is common, `012` is
/// not used by the mockup).
fn tokenize(data: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = data.char_indices().peekable();
    while let Some(&(start, c)) = chars.peek() {
        if c.is_ascii_alphabetic() {
            tokens.push(Token::Command(c));
            chars.next();
        } else if c == '-' || c == '.' || c.is_ascii_digit() {
            let mut end = start;
            let mut seen_dot = false;
            let mut first = true;
            while let Some(&(i, d)) = chars.peek() {
                let fits = d.is_ascii_digit() || (d == '-' && first) || (d == '.' && !seen_dot);
                if !fits {
                    break;
                }
                seen_dot |= d == '.';
                first = false;
                end = i + d.len_utf8();
                chars.next();
            }
            tokens.push(Token::Number(data[start..end].parse().expect("icon path: bad number")));
        } else {
            chars.next();
        }
    }
    tokens
}

fn cubic(from: Pos2, first: Pos2, second: Pos2, to: Pos2) -> Vec<Pos2> {
    let steps = 12;
    (1..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let u = 1.0 - t;
            let v = from.to_vec2() * u * u * u
                + first.to_vec2() * 3.0 * u * u * t
                + second.to_vec2() * 3.0 * u * t * t
                + to.to_vec2() * t * t * t;
            v.to_pos2()
        })
        .collect()
}

/// SVG endpoint arc to points (SVG 1.1, appendix F.6.5), without the end
/// point repeated at the start.
fn arc(from: Pos2, radii: Vec2, rotation: f32, large: bool, sweep: bool, to: Pos2) -> Vec<Pos2> {
    let (mut rx, mut ry) = (radii.x.abs(), radii.y.abs());
    if rx == 0.0 || ry == 0.0 || from == to {
        return vec![to];
    }
    let (sin, cos) = rotation.to_radians().sin_cos();
    let half = (from - to) / 2.0;
    let x1 = cos * half.x + sin * half.y;
    let y1 = -sin * half.x + cos * half.y;
    let fit = x1 * x1 / (rx * rx) + y1 * y1 / (ry * ry);
    if fit > 1.0 {
        rx *= fit.sqrt();
        ry *= fit.sqrt();
    }
    let numerator = (rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1).max(0.0);
    let denominator = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let mut factor = (numerator / denominator).sqrt();
    if large == sweep {
        factor = -factor;
    }
    let cx1 = factor * rx * y1 / ry;
    let cy1 = -factor * ry * x1 / rx;
    let mid = (from.to_vec2() + to.to_vec2()) / 2.0;
    let center = vec2(cos * cx1 - sin * cy1, sin * cx1 + cos * cy1) + mid;
    let angle = |ux: f32, uy: f32| uy.atan2(ux);
    let start = angle((x1 - cx1) / rx, (y1 - cy1) / ry);
    let mut delta = angle((-x1 - cx1) / rx, (-y1 - cy1) / ry) - start;
    let tau = std::f32::consts::TAU;
    if sweep && delta < 0.0 {
        delta += tau;
    } else if !sweep && delta > 0.0 {
        delta -= tau;
    }
    let steps = ((delta.abs() / tau * ARC_STEPS_PER_TURN).ceil() as usize).max(2);
    (1..=steps)
        .map(|i| {
            let theta = start + delta * i as f32 / steps as f32;
            let (x, y) = (rx * theta.cos(), ry * theta.sin());
            (vec2(cos * x - sin * y, sin * x + cos * y) + center).to_pos2()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Icon; 60] = [
        Icon::Search,
        Icon::Star,
        Icon::Folder,
        Icon::FolderOpen,
        Icon::File,
        Icon::Clock,
        Icon::All,
        Icon::Users,
        Icon::Wall,
        Icon::Open,
        Icon::Activity,
        Icon::Import,
        Icon::Export,
        Icon::Shield,
        Icon::Ratio,
        Icon::Grid,
        Icon::List,
        Icon::Zap,
        Icon::Plus,
        Icon::Minus,
        Icon::Monitor,
        Icon::Terminal,
        Icon::Settings,
        Icon::Sliders,
        Icon::X,
        Icon::Right,
        Icon::Down,
        Icon::Upload,
        Icon::Download,
        Icon::Refresh,
        Icon::Up,
        Icon::ArrowDown,
        Icon::Keyboard,
        Icon::Clipboard,
        Icon::Full,
        Icon::FullExit,
        Icon::Maximize,
        Icon::Lock,
        Icon::Eye,
        Icon::Edit,
        Icon::Trash,
        Icon::Copy,
        Icon::Key,
        Icon::Log,
        Icon::Alert,
        Icon::Check,
        Icon::Home,
        Icon::Sidebar,
        Icon::Link,
        Icon::More,
        Icon::Command,
        Icon::Many,
        Icon::Camera,
        Icon::Minimize,
        Icon::Route,
        Icon::Info,
        Icon::Move,
        Icon::Square,
        Icon::External,
        Icon::Plug,
    ];

    #[test]
    fn every_icon_stays_in_its_box() {
        for icon in ALL {
            let points: Vec<Pos2> =
                icon.parts().iter().flat_map(outlines).flat_map(|(points, _)| points).collect();
            assert!(!points.is_empty(), "{icon:?} draws nothing");
            for point in points {
                let inside = (0.0..=24.0).contains(&point.x) && (0.0..=24.0).contains(&point.y);
                assert!(inside, "{icon:?} leaves the 24 box at {point:?}");
            }
        }
    }

    #[test]
    fn path_data_with_touching_numbers_and_relative_arcs() {
        let paths = parse_path("m20 20-3.5-3.5M6 10h.01");
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[0].0, vec![pos2(20.0, 20.0), pos2(16.5, 16.5)]);
        assert!((paths[1].0[1].x - 6.01).abs() < 1e-4);
        // Quarter turn of radius 2 from (3, 7) ends at (5, 5).
        let corner = parse_path("M3 7a2 2 0 0 1 2-2");
        let end = *corner[0].0.last().unwrap();
        assert!(end.distance(pos2(5.0, 5.0)) < 1e-4);
        assert!(corner[0].0.iter().all(|p| p.distance(pos2(5.0, 7.0)) < 2.0 + 1e-4));
    }

    #[test]
    fn closing_returns_to_the_start() {
        let paths = parse_path("M3 10 12 3l9 7z");
        assert_eq!(paths, vec![(vec![pos2(3.0, 10.0), pos2(12.0, 3.0), pos2(21.0, 10.0)], true)]);
    }
}
