use super::*;

struct Single(&'static str);
impl Renderable for Single {
    fn render(&self) -> String {
        self.0.to_string()
    }
}

struct Pair(&'static str, &'static str);
impl Renderable for Pair {
    fn render(&self) -> String {
        format!("{}-{}", self.0, self.1)
    }
}

#[test]
fn render_table() {
    let cases = [
        ("simple", render(Single("hi")), "hi"),
        ("empty", render(Single("")), ""),
        ("pair_combined", render(Pair("a", "b")), "a-b"),
        ("pair_other", render(Pair("x", "y")), "x-y"),
    ];

    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn references_render_through() {
    let s = Single("hi");
    assert_eq!(render(&s), "hi");
    let r: &Single = &s;
    assert_eq!(r.render(), "hi");
}

#[test]
fn boxes_render_through() {
    let b: Box<dyn Renderable> = Box::new(Single("boxed"));
    assert_eq!(render(b), "boxed");
    let b = Box::new(Pair("a", "b"));
    assert_eq!(b.render(), "a-b");
}
