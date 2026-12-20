use super::*;

#[test]
fn form_attrs() {
    assert_eq!(
        form().action("/submit").render(),
        r#"<form action="/submit"></form>"#
    );
    assert_eq!(
        form().method("post").render(),
        r#"<form method="post"></form>"#
    );
    assert_eq!(
        form().enctype("multipart/form-data").render(),
        r#"<form enctype="multipart/form-data"></form>"#
    );
    assert_eq!(
        form().target("_blank").render(),
        r#"<form target="_blank"></form>"#
    );
    assert_eq!(
        form().autocomplete("on").render(),
        r#"<form autocomplete="on"></form>"#
    );
    assert_eq!(
        form().name("myform").render(),
        r#"<form name="myform"></form>"#
    );
    assert_eq!(
        form().accept_charset("UTF-8").render(),
        r#"<form accept-charset="UTF-8"></form>"#
    );
    assert_eq!(
        form().rel("stylesheet").render(),
        r#"<form rel="stylesheet"></form>"#
    );
}

#[test]
fn form_boolean_attrs_table() {
    let cases = [(
        "novalidate",
        form().novalidate().render(),
        r#"<form novalidate></form>"#,
    )];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn label_attrs() {
    assert_eq!(
        label().for_attr("email").render(),
        r#"<label for="email"></label>"#
    );
    assert_eq!(
        label().form_attr("myform").render(),
        r#"<label form="myform"></label>"#
    );
}

#[test]
fn input_attrs() {
    assert_eq!(input().type_attr("text").render(), r#"<input type="text">"#);
    assert_eq!(input().name("field").render(), r#"<input name="field">"#);
    assert_eq!(input().value("hello").render(), r#"<input value="hello">"#);
    assert_eq!(
        input().placeholder("Enter...").render(),
        r#"<input placeholder="Enter...">"#
    );
    assert_eq!(
        input().maxlength("100").render(),
        r#"<input maxlength="100">"#
    );
    assert_eq!(input().minlength("5").render(), r#"<input minlength="5">"#);
    assert_eq!(
        input().pattern("[a-z]+").render(),
        r#"<input pattern="[a-z]+">"#
    );
    assert_eq!(input().size("20").render(), r#"<input size="20">"#);
    assert_eq!(input().min("0").render(), r#"<input min="0">"#);
    assert_eq!(input().max("100").render(), r#"<input max="100">"#);
    assert_eq!(input().step("5").render(), r#"<input step="5">"#);
    assert_eq!(input().src("pic.jpg").render(), r#"<input src="pic.jpg">"#);
    assert_eq!(input().alt("Pic").render(), r#"<input alt="Pic">"#);
    assert_eq!(
        input().accept("image/*").render(),
        r#"<input accept="image/*">"#
    );
    assert_eq!(
        input().autocomplete("off").render(),
        r#"<input autocomplete="off">"#
    );
    assert_eq!(
        input().form_attr("myform").render(),
        r#"<input form="myform">"#
    );
    assert_eq!(
        input().formaction("/upload").render(),
        r#"<input formaction="/upload">"#
    );
    assert_eq!(
        input().formenctype("multipart/form-data").render(),
        r#"<input formenctype="multipart/form-data">"#
    );
    assert_eq!(
        input().formmethod("post").render(),
        r#"<input formmethod="post">"#
    );
    assert_eq!(
        input().formtarget("_blank").render(),
        r#"<input formtarget="_blank">"#
    );
    assert_eq!(input().height("300").render(), r#"<input height="300">"#);
    assert_eq!(input().width("200").render(), r#"<input width="200">"#);
    assert_eq!(input().list("opts").render(), r#"<input list="opts">"#);
    assert_eq!(
        input().spellcheck("true").render(),
        r#"<input spellcheck="true">"#
    );
    assert_eq!(
        input().popovertarget("menu").render(),
        r#"<input popovertarget="menu">"#
    );
    assert_eq!(
        input().popovertargetaction("toggle").render(),
        r#"<input popovertargetaction="toggle">"#
    );
}

#[test]
fn input_boolean_attrs_table() {
    let cases = [
        (
            "required",
            input().required().render(),
            r#"<input required>"#,
        ),
        (
            "disabled",
            input().disabled().render(),
            r#"<input disabled>"#,
        ),
        (
            "readonly",
            input().readonly().render(),
            r#"<input readonly>"#,
        ),
        ("checked", input().checked().render(), r#"<input checked>"#),
        (
            "autofocus",
            input().autofocus().render(),
            r#"<input autofocus>"#,
        ),
        (
            "formnovalidate",
            input().formnovalidate().render(),
            r#"<input formnovalidate>"#,
        ),
        (
            "multiple",
            input().multiple().render(),
            r#"<input multiple>"#,
        ),
    ];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn button_attrs() {
    assert_eq!(
        button().type_attr("submit").render(),
        r#"<button type="submit"></button>"#
    );
    assert_eq!(
        button().form_attr("myform").render(),
        r#"<button form="myform"></button>"#
    );
    assert_eq!(
        button().name("btn").render(),
        r#"<button name="btn"></button>"#
    );
    assert_eq!(
        button().value("ok").render(),
        r#"<button value="ok"></button>"#
    );
    assert_eq!(
        button().popovertarget("menu").render(),
        r#"<button popovertarget="menu"></button>"#
    );
    assert_eq!(
        button().popovertargetaction("toggle").render(),
        r#"<button popovertargetaction="toggle"></button>"#
    );
}

#[test]
fn button_boolean_attrs_table() {
    let cases = [
        (
            "disabled",
            button().disabled().render(),
            r#"<button disabled></button>"#,
        ),
        (
            "autofocus",
            button().autofocus().render(),
            r#"<button autofocus></button>"#,
        ),
    ];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn select_attrs() {
    assert_eq!(
        select().name("choice").render(),
        r#"<select name="choice"></select>"#
    );
    assert_eq!(select().size("5").render(), r#"<select size="5"></select>"#);
    assert_eq!(
        select().form_attr("myform").render(),
        r#"<select form="myform"></select>"#
    );
}

#[test]
fn select_boolean_attrs_table() {
    let cases = [
        (
            "required",
            select().required().render(),
            r#"<select required></select>"#,
        ),
        (
            "disabled",
            select().disabled().render(),
            r#"<select disabled></select>"#,
        ),
        (
            "multiple",
            select().multiple().render(),
            r#"<select multiple></select>"#,
        ),
        (
            "autofocus",
            select().autofocus().render(),
            r#"<select autofocus></select>"#,
        ),
    ];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn datalist_element() {
    assert_eq!(datalist().render(), "<datalist></datalist>");
}

#[test]
fn optgroup_attrs() {
    assert_eq!(
        optgroup().label("Group").render(),
        r#"<optgroup label="Group"></optgroup>"#
    );
    assert_eq!(
        optgroup()
            .append_attrs(vec![
                crate::attributes::attr("disabled").value("true"),
                crate::attributes::attr("label").value("Group")
            ])
            .render(),
        r#"<optgroup disabled="true" label="Group"></optgroup>"#
    );
}

#[test]
fn optgroup_boolean_attrs_table() {
    let cases = [(
        "disabled",
        optgroup().disabled().render(),
        r#"<optgroup disabled></optgroup>"#,
    )];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn option_attrs() {
    assert_eq!(
        option().label("Opt").render(),
        r#"<option label="Opt"></option>"#
    );
    assert_eq!(
        option().value("1").render(),
        r#"<option value="1"></option>"#
    );
}

#[test]
fn option_boolean_attrs_table() {
    let cases = [
        (
            "disabled",
            option().disabled().render(),
            r#"<option disabled></option>"#,
        ),
        (
            "selected",
            option().selected().render(),
            r#"<option selected></option>"#,
        ),
    ];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn textarea_attrs() {
    assert_eq!(
        textarea().name("bio").render(),
        r#"<textarea name="bio"></textarea>"#
    );
    assert_eq!(
        textarea().rows("10").render(),
        r#"<textarea rows="10"></textarea>"#
    );
    assert_eq!(
        textarea().cols("50").render(),
        r#"<textarea cols="50"></textarea>"#
    );
    assert_eq!(
        textarea().placeholder("Tell us...").render(),
        r#"<textarea placeholder="Tell us..."></textarea>"#
    );
    assert_eq!(
        textarea().maxlength("500").render(),
        r#"<textarea maxlength="500"></textarea>"#
    );
    assert_eq!(
        textarea().minlength("10").render(),
        r#"<textarea minlength="10"></textarea>"#
    );
    assert_eq!(
        textarea().autocomplete("off").render(),
        r#"<textarea autocomplete="off"></textarea>"#
    );
    assert_eq!(
        textarea().wrap("soft").render(),
        r#"<textarea wrap="soft"></textarea>"#
    );
    assert_eq!(
        textarea().form_attr("myform").render(),
        r#"<textarea form="myform"></textarea>"#
    );
    assert_eq!(
        textarea().spellcheck("true").render(),
        r#"<textarea spellcheck="true"></textarea>"#
    );
}

#[test]
fn textarea_boolean_attrs_table() {
    let cases = [
        (
            "required",
            textarea().required().render(),
            r#"<textarea required></textarea>"#,
        ),
        (
            "disabled",
            textarea().disabled().render(),
            r#"<textarea disabled></textarea>"#,
        ),
        (
            "readonly",
            textarea().readonly().render(),
            r#"<textarea readonly></textarea>"#,
        ),
        (
            "autofocus",
            textarea().autofocus().render(),
            r#"<textarea autofocus></textarea>"#,
        ),
    ];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn output_attrs() {
    assert_eq!(
        output().for_attr("a b").render(),
        r#"<output for="a b"></output>"#
    );
    assert_eq!(
        output().form_attr("myform").render(),
        r#"<output form="myform"></output>"#
    );
    assert_eq!(
        output().name("result").render(),
        r#"<output name="result"></output>"#
    );
}

#[test]
fn progress_attrs() {
    assert_eq!(
        progress().value("50").render(),
        r#"<progress value="50"></progress>"#
    );
    assert_eq!(
        progress().max("100").render(),
        r#"<progress max="100"></progress>"#
    );
}

#[test]
fn meter_attrs() {
    assert_eq!(
        meter().value("50").render(),
        r#"<meter value="50"></meter>"#
    );
    assert_eq!(meter().min("0").render(), r#"<meter min="0"></meter>"#);
    assert_eq!(meter().max("100").render(), r#"<meter max="100"></meter>"#);
    assert_eq!(meter().low("20").render(), r#"<meter low="20"></meter>"#);
    assert_eq!(meter().high("80").render(), r#"<meter high="80"></meter>"#);
    assert_eq!(
        meter().optimum("50").render(),
        r#"<meter optimum="50"></meter>"#
    );
}

#[test]
fn fieldset_attrs() {
    assert_eq!(
        fieldset().form_attr("myform").render(),
        r#"<fieldset form="myform"></fieldset>"#
    );
    assert_eq!(
        fieldset().name("group").render(),
        r#"<fieldset name="group"></fieldset>"#
    );
}

#[test]
fn fieldset_boolean_attrs_table() {
    let cases = [(
        "disabled",
        fieldset().disabled().render(),
        r#"<fieldset disabled></fieldset>"#,
    )];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn legend_element() {
    assert_eq!(legend().render(), "<legend></legend>");
}
