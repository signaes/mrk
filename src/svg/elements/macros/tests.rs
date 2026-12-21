use super::*;
use crate::renderable::Renderable;

super::define_svg_element!(
    TestCircle,
    "circle",
    cx("cx", "X coordinate."),
    cy("cy", "Y coordinate."),
    r("r", "Radius.")
);
super::define_svg_element!(TestSvgNoAttrs, "svg");
factory!(
    /// Test factory.
    test_circle,
    TestCircle
);

#[test]
fn new_and_default_create_the_tag() {
    assert_eq!(TestSvgNoAttrs::new().render(), "<svg></svg>");
    assert_eq!(TestCircle::default().render(), "<circle></circle>");
    assert_eq!(test_circle().render(), "<circle></circle>");
}

#[test]
fn builder_methods_cover_attrs_and_children() {
    use crate::node::Node;
    let el = TestCircle::new()
        .append_attrs(vec![crate::attributes::attr("class").value("a")])
        .set_attrs(vec![crate::attributes::attr("id").value("main")])
        .set_children(vec![Node::Text("hi".into())])
        .attr("data-x", "1")
        .bool_attr("hidden")
        .data_attr("role", "note");
    assert_eq!(
        el.render(),
        r#"<circle id="main" data-x="1" hidden data-role="note">hi</circle>"#
    );

    let el = TestCircle::new()
        .attr(String::from("data-dynamic"), String::from("v"))
        .data_attr(String::from("key"), "v");
    assert_eq!(
        el.render(),
        r#"<circle data-dynamic="v" data-key="v"></circle>"#
    );
}

#[test]
fn custom_attribute_methods_render_expected_names() {
    assert_eq!(
        TestCircle::new().cx("1").cy("2").r("3").render(),
        r#"<circle cx="1" cy="2" r="3"></circle>"#
    );
}

#[test]
fn globals_and_events_emit_expected_names() {
    assert_eq!(
        TestSvgNoAttrs::new().id("root").onclick("f()").render(),
        r#"<svg id="root" onclick="f()"></svg>"#
    );
}

macro_rules! assert_setter {
    ($method:ident, $attr:literal) => {
        assert_eq!(
            TestSvgNoAttrs::new().$method("v").render(),
            format!("<svg {}=\"v\"></svg>", $attr),
            "method {}",
            stringify!($method)
        );
    };
}

#[test]
fn globals_emit_expected_attribute_names() {
    assert_setter!(id, "id");
    assert_setter!(class, "class");
    assert_setter!(style, "style");
    assert_setter!(tabindex_global, "tabindex");
    assert_setter!(lang_global, "lang");
    assert_setter!(dir, "dir");
    assert_setter!(hidden, "hidden");
    assert_setter!(draggable, "draggable");
    assert_setter!(spellcheck_global, "spellcheck");
    assert_setter!(title_global, "title");
    assert_setter!(translate, "translate");
    assert_setter!(contenteditable, "contenteditable");
    assert_setter!(nonce_global, "nonce");
    assert_setter!(slot, "slot");
    assert_setter!(part, "part");
    assert_setter!(inputmode, "inputmode");
    assert_setter!(enterkeyhint, "enterkeyhint");
    assert_setter!(popover, "popover");
    assert_setter!(custom_element, "is");
    assert_setter!(autofocus_global, "autofocus");
    assert_setter!(form_global, "form");
    assert_setter!(list_global, "list");
    assert_setter!(autocomplete_global, "autocomplete");
}

#[test]
fn events_emit_expected_attribute_names() {
    assert_setter!(onclick, "onclick");
    assert_setter!(onchange, "onchange");
    assert_setter!(oninput, "oninput");
    assert_setter!(onsubmit, "onsubmit");
    assert_setter!(onfocus, "onfocus");
    assert_setter!(onblur, "onblur");
    assert_setter!(onkeydown, "onkeydown");
    assert_setter!(onkeyup, "onkeyup");
    assert_setter!(onmousedown, "onmousedown");
    assert_setter!(onmouseup, "onmouseup");
    assert_setter!(onmouseover, "onmouseover");
    assert_setter!(onmouseout, "onmouseout");
    assert_setter!(onmousemove, "onmousemove");
    assert_setter!(onload, "onload");
}

#[test]
fn aria_methods_emit_expected_attribute_names() {
    assert_setter!(aria_label, "aria-label");
    assert_setter!(aria_labelledby, "aria-labelledby");
    assert_setter!(aria_describedby, "aria-describedby");
    assert_setter!(aria_description, "aria-description");
    assert_setter!(aria_hidden, "aria-hidden");
    assert_setter!(aria_role, "role");
    assert_setter!(aria_live, "aria-live");
    assert_setter!(aria_current, "aria-current");
    assert_setter!(aria_required, "aria-required");
    assert_setter!(aria_disabled, "aria-disabled");
    assert_setter!(aria_expanded, "aria-expanded");
    assert_setter!(aria_selected, "aria-selected");
    assert_setter!(aria_checked, "aria-checked");
    assert_setter!(aria_pressed, "aria-pressed");
    assert_setter!(aria_haspopup, "aria-haspopup");
    assert_setter!(aria_invalid, "aria-invalid");
    assert_setter!(aria_readonly, "aria-readonly");
    assert_setter!(aria_busy, "aria-busy");
    assert_setter!(aria_relevant, "aria-relevant");
    assert_setter!(aria_atomic, "aria-atomic");
    assert_setter!(aria_details, "aria-details");
    assert_setter!(aria_errormessage, "aria-errormessage");
    assert_setter!(aria_controls, "aria-controls");
    assert_setter!(aria_flowto, "aria-flowto");
    assert_setter!(aria_owns, "aria-owns");
    assert_setter!(aria_activedescendant, "aria-activedescendant");
    assert_setter!(aria_keyshortcuts, "aria-keyshortcuts");
    assert_setter!(aria_posinset, "aria-posinset");
    assert_setter!(aria_setsize, "aria-setsize");
    assert_setter!(aria_level, "aria-level");
    assert_setter!(aria_orientation, "aria-orientation");
    assert_setter!(aria_valuemax, "aria-valuemax");
    assert_setter!(aria_valuemin, "aria-valuemin");
    assert_setter!(aria_valuenow, "aria-valuenow");
    assert_setter!(aria_valuetext, "aria-valuetext");
    assert_setter!(aria_colcount, "aria-colcount");
    assert_setter!(aria_rowcount, "aria-rowcount");
    assert_setter!(aria_colindex, "aria-colindex");
    assert_setter!(aria_rowindex, "aria-rowindex");
    assert_setter!(aria_colspan, "aria-colspan");
    assert_setter!(aria_rowspan, "aria-rowspan");
    assert_setter!(aria_colheader, "aria-colheader");
    assert_setter!(aria_rowheader, "aria-rowheader");
    assert_setter!(aria_modal, "aria-modal");
    assert_setter!(aria_multiline, "aria-multiline");
    assert_setter!(aria_multiselectable, "aria-multiselectable");
    assert_setter!(aria_dropeffect, "aria-dropeffect");
    assert_setter!(aria_roledescription, "aria-roledescription");
}

#[test]
fn conversions_render_and_node_work() {
    let circle = TestCircle::new().cx("1");
    let element: crate::element::Element = circle.into();
    assert_eq!(element.render(), r#"<circle cx="1"></circle>"#);

    let circle = TestCircle::new().r("2");
    let node: crate::node::Node = circle.into();
    assert_eq!(
        crate::Renderable::render(&node),
        r#"<circle r="2"></circle>"#
    );

    let circle = TestCircle::new().cy("3");
    assert_eq!(
        crate::renderable::Renderable::render(&circle),
        r#"<circle cy="3"></circle>"#
    );
}
