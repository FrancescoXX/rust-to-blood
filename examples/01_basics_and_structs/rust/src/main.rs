use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Dot,
    Rect { origin: Point, width: i64, height: i64 },
}

impl fmt::Display for Shape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Shape::Dot => write!(f, "Dot"),
            Shape::Rect { origin, width, height } => {
                write!(f, "Rect(({}, {}), {}x{})", origin.x, origin.y, width, height)
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub title: String,
    pub priority: u64,
}

impl Task {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            priority: 1,
        }
    }

    pub fn summary(&self) -> String {
        format!("[P{}] {}", self.priority, self.title)
    }
}

pub fn area(s: Shape) -> i64 {
    match s {
        Shape::Dot => 0,
        Shape::Rect { width, height, .. } => width * height,
    }
}

pub fn describe_option(v: Option<i64>) -> String {
    if let Some(n) = v {
        format!("value={n}")
    } else {
        "empty".to_string()
    }
}

fn main() {
    let mut total: i64 = 0;
    let rect = Shape::Rect {
        origin: Point { x: 1, y: 2 },
        width: 4,
        height: 5,
    };
    total += area(rect);
    let task = Task::new("Learn Blood");
    println!("{} area={} | {}", rect, total, task.summary());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shapes_and_mutation() {
        let mut total: i64 = 0;
        let rect = Shape::Rect {
            origin: Point { x: 1, y: 2 },
            width: 4,
            height: 5,
        };
        total += area(rect);
        assert_eq!(total, 20);
        assert_eq!(area(Shape::Dot), 0);
    }

    #[test]
    fn test_task_defaults_and_options() {
        let t = Task::new("Ship v1");
        assert_eq!(t.priority, 1);
        assert_eq!(t.summary(), "[P1] Ship v1");
        assert_eq!(describe_option(Some(42)), "value=42");
        assert_eq!(describe_option(None), "empty");
    }
}
