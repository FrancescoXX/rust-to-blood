/// Returning a borrow derived from two inputs requires explicit lifetime `'a`.
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

/// Structs holding borrowed references must carry a lifetime parameter `'a`.
pub struct Excerpt<'a> {
    pub title: &'a str,
    pub body: &'a str,
}

impl<'a> Excerpt<'a> {
    pub fn first_line(&self) -> &'a str {
        self.body.split('\n').next().unwrap_or("")
    }
}

/// Explicit mutable borrow and explicit ownership transfer (move).
pub fn append_tag(buf: &mut String, tag: &str) {
    buf.push_str(" [");
    buf.push_str(tag);
    buf.push(']');
}

pub fn consume_and_measure(owned: String) -> usize {
    owned.len()
}

fn main() {
    let a = String::from("systems");
    let b = String::from("blood-lang");
    println!("longest: {}", longest(&a, &b));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest_borrow() {
        let a = String::from("rust");
        let b = String::from("blood");
        assert_eq!(longest(&a, &b), "blood");
    }

    #[test]
    fn test_excerpt_view() {
        let doc = String::from("first line\nsecond line");
        let ex = Excerpt {
            title: "Note",
            body: &doc,
        };
        assert_eq!(ex.first_line(), "first line");
    }

    #[test]
    fn test_mut_borrow_and_move() {
        let mut s = String::from("hello");
        append_tag(&mut s, "verified");
        assert_eq!(s, "hello [verified]");
        let len = consume_and_measure(s);
        assert_eq!(len, 16);
    }
}
