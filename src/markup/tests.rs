#[cfg(all(test, feature = "html"))]
mod html_macro_tests {
    use crate::{Node, Renderable};

    #[test]
    fn builds_nested_tree_with_attributes() {
        let tree = crate::html! { div(class="a b c" id="container") {
            span(class="text") { "ok" }
            div() { "sibling" }
            div(data-value="true") { ul() { li() { "1" } li(class="second") { "2" } } }
        } };

        assert_eq!(tree.name, "div");
        assert_eq!(tree.attributes.len(), 2);
        assert_eq!(tree.attributes[0].key, "class");
        assert_eq!(tree.attributes[1].key, "id");
        assert_eq!(tree.children.len(), 3);
        assert_eq!(
            tree.render(),
            r#"<div class="a b c" id="container"><span class="text">ok</span><div>sibling</div><div data-value="true"><ul><li>1</li><li class="second">2</li></ul></div></div>"#
        );
    }

    #[test]
    fn dashed_attribute_keys() {
        let tree = crate::html! { button(aria-label="close" data-role="dismiss") { "x" } };
        assert_eq!(
            tree.render(),
            r#"<button aria-label="close" data-role="dismiss">x</button>"#
        );
    }

    #[test]
    fn void_elements_without_braces() {
        assert_eq!(
            crate::html! { img(src="x.png") }.render(),
            r#"<img src="x.png">"#
        );
        assert_eq!(crate::html! { br() }.render(), "<br>");
    }

    #[test]
    fn empty_braces_are_allowed() {
        assert_eq!(crate::html! { div() {} }.render(), "<div></div>");
    }

    #[test]
    fn text_is_escaped() {
        let tree = crate::html! { p() { "a < b & c" } };
        assert_eq!(tree.render(), "<p>a &lt; b &amp; c</p>");
    }

    #[test]
    fn mixed_text_and_element_children() {
        let tree = crate::html! { p() { "hello " strong() { "world" } "!" } };
        assert_eq!(tree.children.len(), 3);
        // Iterate over a mix of children so each matches! line is exercised
        // with both true and false: Text and Element.
        let mut results: Vec<(bool, bool)> = Vec::new();
        for child in &tree.children {
            let is_text = matches!(child, Node::Text(_));
            let is_element = matches!(child, Node::Element(_));
            results.push((is_text, is_element));
        }
        assert_eq!(results, vec![(true, false), (false, true), (true, false)]);
        assert_eq!(tree.render(), "<p>hello <strong>world</strong>!</p>");
    }

    #[test]
    fn raw_child_renders_unescaped() {
        let tree = crate::el("p").set_children(crate::nodes![crate::html::Raw::str("<b>x</b>")]);
        assert_eq!(tree.render(), "<p><b>x</b></p>");
    }

    #[test]
    fn result_composes_with_element_api() {
        let page = crate::el("section")
            .set_children(crate::nodes![crate::html! { h1() { "Title" } }, "tail",]);
        assert_eq!(page.render(), "<section><h1>Title</h1>tail</section>");
    }

    #[test]
    fn boolean_attribute_renders_without_value() {
        // `disabled` with no `=` is a boolean attribute; renders as just
        // the key, e.g. `<input disabled>`.
        let tree = crate::html! { input(type="checkbox" disabled) {} };
        assert_eq!(tree.render(), r#"<input type="checkbox" disabled>"#);
    }

    #[test]
    fn boolean_attribute_mixed_with_key_value() {
        // Boolean attributes can be interleaved with key-value ones.
        let tree = crate::html! {
            input(type="text" required disabled class="a" autofocus)
        };
        assert_eq!(
            tree.render(),
            r#"<input type="text" required disabled class="a" autofocus>"#
        );
    }

    #[test]
    fn boolean_attribute_inside_children() {
        // Boolean attributes work on elements with children too.
        let tree = crate::html! {
            button(disabled class="btn") { "Can't click" }
        };
        assert_eq!(
            tree.render(),
            r#"<button disabled class="btn">Can't click</button>"#
        );
    }

    #[test]
    fn boolean_attribute_with_dashed_key() {
        let tree = crate::html! { div(aria-hidden data-foo-bar) {} };
        assert_eq!(tree.render(), r#"<div aria-hidden data-foo-bar></div>"#);
    }

    // ── { expr } interpolation ───────────────────────────────────

    #[test]
    fn interpolate_string_child_is_escaped() {
        let text = String::from("a < b & c");
        let tree = crate::html! { p() { {text} } };
        assert_eq!(tree.render(), "<p>a &lt; b &amp; c</p>");
    }

    #[test]
    fn interpolate_str_child() {
        let text: &'static str = "hello";
        let tree = crate::html! { p() { {text} } };
        assert_eq!(tree.render(), "<p>hello</p>");
    }

    #[test]
    fn interpolate_element_child() {
        let inner = crate::el("strong").set_children(crate::nodes!["bold"]);
        let tree = crate::html! { p() { "not " {inner} } };
        assert_eq!(tree.render(), "<p>not <strong>bold</strong></p>");
    }

    #[test]
    fn interpolate_raw_child_is_not_escaped() {
        let tree = crate::html! { div() { {crate::html::Raw::string("<b>x</b>".to_string())} } };
        assert_eq!(tree.render(), "<div><b>x</b></div>");
    }

    #[test]
    fn interpolate_generic_node_child_layout() {
        // The motivating use case: a layout function splicing an
        // `Into<Node>` parameter into a page skeleton.
        fn layout<T: Into<crate::Node>>(children: T) -> String {
            crate::html! {
                html() {
                    head() {
                        title() { "Studio Shil" }
                        meta(name="viewport" content="width=device-width, initial-scale=1.0")
                        link(rel="stylesheet" href="/assets/css/variables.css")
                        link(rel="stylesheet" href="/assets/css/components.css?v=2")
                    }
                    body() { {children} }
                }
            }
            .render()
        }
        let out = layout(crate::el("p").set_children(crate::nodes!["hi"]));
        assert!(out.contains("<head><title>Studio Shil</title>"));
        assert!(out.contains(r#"<link rel="stylesheet" href="/assets/css/components.css?v=2">"#));
        assert!(out.contains("<body><p>hi</p></body>"));
    }

    #[test]
    fn interpolate_attr_value_str() {
        let href: &'static str = "/home";
        let tree = crate::html! { a(href = {href}) { "home" } };
        assert_eq!(tree.render(), r#"<a href="/home">home</a>"#);
    }

    #[test]
    fn interpolate_attr_value_string() {
        let cls = String::from("btn primary");
        let tree = crate::html! { div(class = {cls}) {} };
        assert_eq!(tree.render(), r#"<div class="btn primary"></div>"#);
    }

    #[test]
    fn interpolate_dashed_attr_value() {
        let v = String::from("42");
        let tree = crate::html! { div(data-value = {v} aria-label = {"close"}) {} };
        assert_eq!(
            tree.render(),
            r#"<div data-value="42" aria-label="close"></div>"#
        );
    }

    #[test]
    fn interpolate_attr_mixed_with_literal_and_boolean() {
        let id = String::from("main");
        let tree = crate::html! { input(type="text" id = {id} required) };
        assert_eq!(tree.render(), r#"<input type="text" id="main" required>"#);
    }
}

#[cfg(all(test, feature = "svg"))]
mod svg_macro_tests {
    use crate::Renderable;

    #[test]
    fn builds_svg_tree() {
        let icon = crate::svg! { svg(viewBox="0 0 10 10") {
            circle(cx="5" cy="5" r="4")
            line(x1="0" y1="0" x2="10" y2="10" stroke-width="1")
        } };

        assert_eq!(icon.name, "svg");
        assert_eq!(icon.children.len(), 2);
        assert_eq!(
            icon.render(),
            r#"<svg viewBox="0 0 10 10"><circle cx="5" cy="5" r="4"></circle><line x1="0" y1="0" x2="10" y2="10" stroke-width="1"></line></svg>"#
        );
    }

    #[test]
    fn svg_text_child() {
        let label = crate::svg! { text(x="1" y="2") { "hi" } };
        assert_eq!(label.render(), r#"<text x="1" y="2">hi</text>"#);
    }

    #[test]
    fn snake_case_factory_names() {
        let defs = crate::svg! { defs() {
            linear_gradient(id="g") { stop(offset="0" stop-color="red") }
        } };
        assert_eq!(
            defs.render(),
            r#"<defs><linearGradient id="g"><stop offset="0" stop-color="red"></stop></linearGradient></defs>"#
        );
    }

    #[test]
    fn svg_result_is_element() {
        let el = crate::svg! { rect(width="10" height="20") };
        assert_eq!(el.name, "rect");
        assert_eq!(el.attributes.len(), 2);
        assert_eq!(el.render(), r#"<rect width="10" height="20"></rect>"#);
    }

    #[test]
    fn svg_boolean_attributes_render_without_value() {
        // CamelCase identifiers (such as `noValidate`) work as boolean flags.
        let tree = crate::svg! { circle(cx="5" cy="5" r="4" noValidate) };
        assert_eq!(
            tree.render(),
            r#"<circle cx="5" cy="5" r="4" noValidate></circle>"#
        );
    }

    #[test]
    fn svg_interpolate_attr_value() {
        let w = String::from("10");
        let icon = crate::svg! { rect(width = {w} height="20") };
        assert_eq!(icon.render(), r#"<rect width="10" height="20"></rect>"#);
    }

    #[test]
    fn svg_interpolate_dashed_attr_value() {
        let color: &'static str = "red";
        let icon = crate::svg! { stop(offset="0" stop-color = {color}) };
        assert_eq!(
            icon.render(),
            r#"<stop offset="0" stop-color="red"></stop>"#
        );
    }

    #[test]
    fn svg_interpolate_text_child() {
        let label = String::from("hi <there>");
        let t = crate::svg! { text(x="1" y="2") { {label} } };
        assert_eq!(t.render(), r#"<text x="1" y="2">hi &lt;there&gt;</text>"#);
    }

    #[test]
    fn svg_empty_children_are_allowed() {
        assert_eq!(crate::svg! { svg() {} }.render(), "<svg></svg>");
    }

    #[test]
    fn svg_interpolate_element_child() {
        let c = crate::svg! { circle(cx="5" cy="5" r="4") };
        let icon = crate::svg! { svg(viewBox="0 0 10 10") { {c} } };
        assert_eq!(
            icon.render(),
            r#"<svg viewBox="0 0 10 10"><circle cx="5" cy="5" r="4"></circle></svg>"#
        );
    }
}
