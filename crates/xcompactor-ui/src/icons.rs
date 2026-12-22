use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke};

#[derive(Clone, Copy)]
pub enum Icon {
    X,
    Plus,
    Search,
    Globe,
    Sun,
    Moon,
    Settings,
    Sliders,
    Trash,
    CheckCircle,
    Clock,
    FolderOpen,
    Film,
    Image,
    Music,
    FileText,
    FileCode,
    Archive,
    File,
    Play,
    Upload,
    Gauge,
    Layers,
    History,
    RotateCcw,
    AlertCircle,
}

fn p(rect: Rect, x: f32, y: f32) -> Pos2 {
    Pos2::new(
        rect.min.x + rect.width() * (x / 24.0),
        rect.min.y + rect.height() * (y / 24.0),
    )
}

fn stroke(rect: Rect, stroke_px: f32) -> Stroke {
    // Keep the visual stroke weight consistent regardless of icon pixel size.
    let scale = rect.width() / 24.0;
    Stroke::new((stroke_px / scale).max(1.0), Color32::WHITE)
}

fn line(painter: &Painter, rect: Rect, color: Color32, width: f32, a: (f32, f32), b: (f32, f32)) {
    painter.line_segment(
        [p(rect, a.0, a.1), p(rect, b.0, b.1)],
        Stroke::new(width, color),
    );
}

fn polyline(painter: &Painter, rect: Rect, color: Color32, width: f32, points: &[(f32, f32)]) {
    let pts: Vec<Pos2> = points.iter().map(|(x, y)| p(rect, *x, *y)).collect();
    painter.add(Shape::line(pts, Stroke::new(width, color)));
}

fn circle(painter: &Painter, rect: Rect, color: Color32, width: f32, cx: f32, cy: f32, r: f32) {
    painter.circle_stroke(
        p(rect, cx, cy),
        rect.width() * (r / 24.0),
        Stroke::new(width, color),
    );
}

fn rect_outline(
    painter: &Painter,
    rect: Rect,
    color: Color32,
    width: f32,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    radius: f32,
) {
    let r = Rect::from_min_max(p(rect, x1, y1), p(rect, x2, y2));
    painter.rect_stroke(
        r,
        egui::CornerRadius::same(radius.max(0.0) as u8),
        Stroke::new(width, color),
        egui::StrokeKind::Inside,
    );
}

pub fn paint_icon(painter: &Painter, icon: Icon, rect: Rect, color: Color32, width: f32) {
    let _ = stroke(rect, width);
    match icon {
        Icon::X => {
            line(painter, rect, color, width, (6.0, 6.0), (18.0, 18.0));
            line(painter, rect, color, width, (18.0, 6.0), (6.0, 18.0));
        }
        Icon::Plus => {
            line(painter, rect, color, width, (12.0, 5.0), (12.0, 19.0));
            line(painter, rect, color, width, (5.0, 12.0), (19.0, 12.0));
        }
        Icon::Search => {
            circle(painter, rect, color, width, 11.0, 11.0, 7.0);
            line(painter, rect, color, width, (16.0, 16.0), (21.0, 21.0));
        }
        Icon::Globe => {
            circle(painter, rect, color, width, 12.0, 12.0, 9.0);
            line(painter, rect, color, width, (3.0, 12.0), (21.0, 12.0));
            line(painter, rect, color, width, (12.0, 3.0), (12.0, 21.0));
            polyline(
                painter,
                rect,
                color,
                width,
                &[(12.0, 3.0), (8.0, 8.0), (8.0, 16.0), (12.0, 21.0)],
            );
            polyline(
                painter,
                rect,
                color,
                width,
                &[(12.0, 3.0), (16.0, 8.0), (16.0, 16.0), (12.0, 21.0)],
            );
        }
        Icon::Sun => {
            circle(painter, rect, color, width, 12.0, 12.0, 4.0);
            for i in 0..8 {
                let a = std::f32::consts::PI * 2.0 * i as f32 / 8.0;
                let (s, c) = a.sin_cos();
                line(
                    painter,
                    rect,
                    color,
                    width,
                    (12.0 + c * 6.5, 12.0 + s * 6.5),
                    (12.0 + c * 9.0, 12.0 + s * 9.0),
                );
            }
        }
        Icon::Moon => {
            let mut pts = Vec::new();
            for i in 0..=18 {
                let a = std::f32::consts::PI * (1.0 + i as f32 / 18.0);
                pts.push((12.0 + a.cos() * 9.0, 12.0 + a.sin() * 9.0));
            }
            for i in 0..=14 {
                let a = std::f32::consts::PI * (2.0 - i as f32 / 14.0);
                pts.push((16.5 + a.cos() * 7.2, 12.0 + a.sin() * 7.2));
            }
            polyline(painter, rect, color, width, &pts);
        }
        Icon::Settings => {
            circle(painter, rect, color, width, 12.0, 12.0, 3.0);
            circle(painter, rect, color, width, 12.0, 12.0, 7.0);
            for i in 0..8 {
                let a = std::f32::consts::PI * 2.0 * i as f32 / 8.0;
                let (s, c) = a.sin_cos();
                line(
                    painter,
                    rect,
                    color,
                    width,
                    (12.0 + c * 7.0, 12.0 + s * 7.0),
                    (12.0 + c * 9.6, 12.0 + s * 9.6),
                );
            }
        }
        Icon::Sliders => {
            line(painter, rect, color, width, (3.0, 6.0), (21.0, 6.0));
            line(painter, rect, color, width, (3.0, 12.0), (21.0, 12.0));
            line(painter, rect, color, width, (3.0, 18.0), (21.0, 18.0));
            line(painter, rect, color, width, (8.0, 3.5), (8.0, 8.5));
            line(painter, rect, color, width, (16.0, 9.5), (16.0, 14.5));
            line(painter, rect, color, width, (10.0, 15.5), (10.0, 20.5));
        }
        Icon::Trash => {
            line(painter, rect, color, width, (3.0, 6.0), (21.0, 6.0));
            polyline(
                painter,
                rect,
                color,
                width,
                &[(8.0, 6.0), (8.0, 3.0), (16.0, 3.0), (16.0, 6.0)],
            );
            polyline(
                painter,
                rect,
                color,
                width,
                &[(5.0, 6.0), (6.0, 21.0), (18.0, 21.0), (19.0, 6.0)],
            );
            line(painter, rect, color, width, (10.0, 10.0), (10.0, 17.0));
            line(painter, rect, color, width, (14.0, 10.0), (14.0, 17.0));
        }
        Icon::CheckCircle => {
            circle(painter, rect, color, width, 12.0, 12.0, 9.0);
            polyline(
                painter,
                rect,
                color,
                width,
                &[(8.0, 12.5), (11.0, 15.5), (16.5, 9.0)],
            );
        }
        Icon::Clock | Icon::History => {
            circle(painter, rect, color, width, 12.0, 12.0, 8.5);
            polyline(
                painter,
                rect,
                color,
                width,
                &[(12.0, 7.0), (12.0, 12.0), (16.0, 14.0)],
            );
            if matches!(icon, Icon::History) {
                polyline(
                    painter,
                    rect,
                    color,
                    width,
                    &[(3.0, 8.0), (3.5, 12.0), (7.0, 9.5)],
                );
            }
        }
        Icon::FolderOpen => {
            polyline(
                painter,
                rect,
                color,
                width,
                &[
                    (3.0, 19.0),
                    (3.0, 6.0),
                    (10.0, 6.0),
                    (12.0, 9.0),
                    (20.0, 9.0),
                    (20.0, 12.0),
                ],
            );
            polyline(
                painter,
                rect,
                color,
                width,
                &[
                    (3.0, 19.0),
                    (6.0, 12.0),
                    (22.0, 12.0),
                    (19.0, 19.0),
                    (3.0, 19.0),
                ],
            );
        }
        Icon::Film => {
            rect_outline(painter, rect, color, width, 3.0, 4.0, 21.0, 20.0, 2.0);
            line(painter, rect, color, width, (7.5, 4.0), (7.5, 20.0));
            line(painter, rect, color, width, (16.5, 4.0), (16.5, 20.0));
            for y in [8.0, 12.0, 16.0] {
                line(painter, rect, color, width, (3.0, y), (7.5, y));
                line(painter, rect, color, width, (16.5, y), (21.0, y));
            }
        }
        Icon::Image => {
            rect_outline(painter, rect, color, width, 3.0, 5.0, 21.0, 19.0, 2.0);
            circle(painter, rect, color, width, 8.5, 10.0, 1.8);
            polyline(
                painter,
                rect,
                color,
                width,
                &[(21.0, 15.0), (16.0, 10.0), (5.0, 20.0)],
            );
        }
        Icon::Music => {
            polyline(
                painter,
                rect,
                color,
                width,
                &[(8.5, 18.0), (8.5, 6.0), (20.0, 4.0), (20.0, 16.0)],
            );
            circle(painter, rect, color, width, 6.0, 18.0, 2.5);
            circle(painter, rect, color, width, 17.5, 16.0, 2.5);
        }
        Icon::FileText | Icon::FileCode | Icon::File => {
            polyline(
                painter,
                rect,
                color,
                width,
                &[
                    (6.0, 3.0),
                    (14.0, 3.0),
                    (19.0, 8.0),
                    (19.0, 21.0),
                    (6.0, 21.0),
                    (6.0, 3.0),
                ],
            );
            polyline(
                painter,
                rect,
                color,
                width,
                &[(14.0, 3.0), (14.0, 8.0), (19.0, 8.0)],
            );
            match icon {
                Icon::FileText => {
                    line(painter, rect, color, width, (9.0, 12.0), (16.0, 12.0));
                    line(painter, rect, color, width, (9.0, 16.0), (16.0, 16.0));
                }
                Icon::FileCode => {
                    polyline(
                        painter,
                        rect,
                        color,
                        width,
                        &[(10.5, 12.0), (8.0, 15.0), (10.5, 18.0)],
                    );
                    polyline(
                        painter,
                        rect,
                        color,
                        width,
                        &[(14.0, 12.0), (16.5, 15.0), (14.0, 18.0)],
                    );
                }
                _ => {}
            }
        }
        Icon::Archive => {
            rect_outline(painter, rect, color, width, 3.0, 4.0, 21.0, 8.0, 1.0);
            polyline(
                painter,
                rect,
                color,
                width,
                &[(5.0, 8.0), (5.0, 20.0), (19.0, 20.0), (19.0, 8.0)],
            );
            line(painter, rect, color, width, (10.0, 12.0), (14.0, 12.0));
        }
        Icon::Play => {
            let pts = vec![p(rect, 7.0, 5.0), p(rect, 19.0, 12.0), p(rect, 7.0, 19.0)];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Upload => {
            line(painter, rect, color, width, (12.0, 16.0), (12.0, 4.0));
            polyline(
                painter,
                rect,
                color,
                width,
                &[(7.0, 9.0), (12.0, 4.0), (17.0, 9.0)],
            );
            polyline(
                painter,
                rect,
                color,
                width,
                &[(4.0, 16.0), (4.0, 20.0), (20.0, 20.0), (20.0, 16.0)],
            );
        }
        Icon::Gauge => {
            circle(painter, rect, color, width, 12.0, 12.0, 8.5);
            polyline(painter, rect, color, width, &[(12.0, 12.0), (16.0, 8.0)]);
            painter.circle_filled(p(rect, 12.0, 12.0), rect.width() * 0.045, color);
        }
        Icon::Layers => {
            polyline(
                painter,
                rect,
                color,
                width,
                &[
                    (12.0, 3.0),
                    (21.0, 8.0),
                    (12.0, 13.0),
                    (3.0, 8.0),
                    (12.0, 3.0),
                ],
            );
            polyline(
                painter,
                rect,
                color,
                width,
                &[(3.0, 12.0), (12.0, 17.0), (21.0, 12.0)],
            );
            polyline(
                painter,
                rect,
                color,
                width,
                &[(3.0, 16.0), (12.0, 21.0), (21.0, 16.0)],
            );
        }
        Icon::RotateCcw => {
            circle(painter, rect, color, width, 12.0, 12.0, 8.0);
            polyline(
                painter,
                rect,
                color,
                width,
                &[(3.5, 8.0), (4.0, 12.5), (8.0, 10.0)],
            );
            polyline(
                painter,
                rect,
                color,
                width,
                &[(12.0, 8.0), (12.0, 12.0), (15.5, 14.0)],
            );
        }
        Icon::AlertCircle => {
            circle(painter, rect, color, width, 12.0, 12.0, 9.0);
            line(painter, rect, color, width, (12.0, 7.5), (12.0, 13.0));
            painter.circle_filled(p(rect, 12.0, 16.5), rect.width() * 0.04, color);
        }
    }
}
