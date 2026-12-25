//! One type, three shapes, and each shape carries only the data it needs.

use std::f64::consts::PI;

pub enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

impl Shape {
    pub fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => PI * radius * radius,
            Shape::Rectangle { width, height } => width * height,
            Shape::Triangle { base, height } => base * height / 2.0,
        }
    }

    /// The outline, in the language of SVG paths, centered on zero.
    pub fn path(&self) -> String {
        match self {
            Shape::Circle { radius: r } => {
                format!(
                    "M-{r} 0a{r} {r} 0 1 0 {d} 0a{r} {r} 0 1 0 -{d} 0z",
                    d = r * 2.0
                )
            }
            Shape::Rectangle {
                width: w,
                height: h,
            } => {
                format!("M-{x} -{y}h{w}v{h}h-{w}z", x = w / 2.0, y = h / 2.0)
            }
            Shape::Triangle { base: b, height: h } => {
                format!("M0 -{y}L{x} {y}H-{x}z", x = b / 2.0, y = h / 2.0)
            }
        }
    }
}

fn read(line: &str) -> Option<Shape> {
    let mut parts = line.split(' ');
    let name = parts.next()?;
    let mut size = || parts.next()?.parse::<f64>().ok();
    match name {
        "circle" => Some(Shape::Circle { radius: size()? }),
        "rectangle" => Some(Shape::Rectangle {
            width: size()?,
            height: size()?,
        }),
        "triangle" => Some(Shape::Triangle {
            base: size()?,
            height: size()?,
        }),
        _ => None,
    }
}

/// Takes one shape per line; answers "area|path" for each, or "?".
pub fn draw(input: &str) -> String {
    let lines = input.lines().map(|line| match read(line) {
        Some(shape) => format!("{:.1}|{}", shape.area(), shape.path()),
        None => "?".to_string(),
    });
    lines.collect::<Vec<_>>().join("\n")
}

labkit::text_demo!(draw);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_each_shape() {
        assert_eq!(
            Shape::Triangle {
                base: 4.0,
                height: 3.0
            }
            .area(),
            6.0
        );
        assert_eq!(draw("rectangle 4 2"), "8.0|M-2 -1h4v2h-4z");
    }

    #[test]
    fn an_unknown_or_unfinished_shape_is_not_a_shape() {
        assert_eq!(draw("hexagon 3\nrectangle 4"), "?\n?");
    }
}
