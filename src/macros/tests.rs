use crate::{Node, Renderable};

#[test]
fn nodes_macro_builds_empty_and_mixed_lists() {
    let empty = crate::nodes![];
    assert!(empty.is_empty());

    let list = crate::nodes!["a", String::from("b"), crate::el("i")];
    assert_eq!(list.len(), 3);
    assert_eq!(list[0], Node::Text("a".into()));
    let p = crate::el("p").set_children(list);
    assert_eq!(p.render(), "<p>ab<i></i></p>");
}
