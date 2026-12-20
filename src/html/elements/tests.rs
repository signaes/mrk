use super::*;
use crate::constants::VOID_HTML_ELEMENTS;

fn is_void(tag: &str) -> bool {
    VOID_HTML_ELEMENTS.contains(&tag)
}

fn expected_attr(tag: &str, attr: &str) -> String {
    if is_void(tag) {
        format!("<{tag} {attr}=\"v\">")
    } else {
        format!("<{tag} {attr}=\"v\"></{tag}>")
    }
}

fn expected_bool(tag: &str, attr: &str) -> String {
    if is_void(tag) {
        format!("<{tag} {attr}>")
    } else {
        format!("<{tag} {attr}></{tag}>")
    }
}

fn check(failures: &mut Vec<String>, name: &str, actual: String, expected: String) {
    if actual != expected {
        failures.push(format!("{name}: expected {expected}, got {actual}"));
    }
}

macro_rules! check_attr {
    ($failures:ident, $ty:ident, $method:ident, $tag:literal, $attr:literal) => {
        check(
            &mut $failures,
            concat!(stringify!($ty), "::", stringify!($method)),
            $ty::new().$method("v").render(),
            expected_attr($tag, $attr),
        );
    };
}

macro_rules! check_bool {
    ($failures:ident, $ty:ident, $method:ident, $tag:literal, $attr:literal) => {
        check(
            &mut $failures,
            concat!(stringify!($ty), "::", stringify!($method)),
            $ty::new().$method().render(),
            expected_bool($tag, $attr),
        );
    };
}

#[test]
fn every_generated_attribute_method_renders_its_attribute() {
    let mut failures = Vec::new();
    check_attr!(failures, HtmlBase, href, "base", "href");
    check_attr!(failures, HtmlBase, target, "base", "target");
    check_attr!(failures, HtmlLink, href, "link", "href");
    check_attr!(failures, HtmlLink, rel, "link", "rel");
    check_attr!(failures, HtmlLink, type_attr, "link", "type");
    check_attr!(failures, HtmlLink, media, "link", "media");
    check_attr!(failures, HtmlLink, sizes, "link", "sizes");
    check_attr!(failures, HtmlLink, crossorigin, "link", "crossorigin");
    check_attr!(failures, HtmlLink, integrity, "link", "integrity");
    check_attr!(failures, HtmlLink, hreflang, "link", "hreflang");
    check_attr!(failures, HtmlLink, referrerpolicy, "link", "referrerpolicy");
    check_attr!(failures, HtmlLink, as_attr, "link", "as");
    check_attr!(failures, HtmlLink, color, "link", "color");
    check_attr!(failures, HtmlLink, fetchpriority, "link", "fetchpriority");
    check_attr!(failures, HtmlLink, imagesizes, "link", "imagesizes");
    check_attr!(failures, HtmlLink, imagesrcset, "link", "imagesrcset");
    check_attr!(failures, HtmlMeta, name, "meta", "name");
    check_attr!(failures, HtmlMeta, content, "meta", "content");
    check_attr!(failures, HtmlMeta, charset, "meta", "charset");
    check_attr!(failures, HtmlMeta, http_equiv, "meta", "http-equiv");
    check_attr!(failures, HtmlMeta, media, "meta", "media");
    check_attr!(failures, HtmlStyle, type_attr, "style", "type");
    check_attr!(failures, HtmlStyle, media, "style", "media");
    check_attr!(failures, HtmlStyle, nonce, "style", "nonce");
    check_attr!(failures, HtmlStyle, title, "style", "title");
    check_attr!(failures, HtmlStyle, blocking, "style", "blocking");
    check_attr!(failures, HtmlIns, cite, "ins", "cite");
    check_attr!(failures, HtmlIns, datetime, "ins", "datetime");
    check_attr!(failures, HtmlDel, cite, "del", "cite");
    check_attr!(failures, HtmlDel, datetime, "del", "datetime");
    check_attr!(failures, HtmlIframe, src, "iframe", "src");
    check_attr!(failures, HtmlIframe, srcdoc, "iframe", "srcdoc");
    check_attr!(failures, HtmlIframe, name, "iframe", "name");
    check_attr!(failures, HtmlIframe, width, "iframe", "width");
    check_attr!(failures, HtmlIframe, height, "iframe", "height");
    check_attr!(failures, HtmlIframe, loading, "iframe", "loading");
    check_attr!(
        failures,
        HtmlIframe,
        referrerpolicy,
        "iframe",
        "referrerpolicy"
    );
    check_attr!(failures, HtmlIframe, sandbox, "iframe", "sandbox");
    check_attr!(failures, HtmlIframe, allow, "iframe", "allow");
    check_attr!(failures, HtmlIframe, csp, "iframe", "csp");
    check_attr!(failures, HtmlEmbed, src, "embed", "src");
    check_attr!(failures, HtmlEmbed, type_attr, "embed", "type");
    check_attr!(failures, HtmlEmbed, width, "embed", "width");
    check_attr!(failures, HtmlEmbed, height, "embed", "height");
    check_attr!(failures, HtmlObject, data, "object", "data");
    check_attr!(failures, HtmlObject, type_attr, "object", "type");
    check_attr!(failures, HtmlObject, name, "object", "name");
    check_attr!(failures, HtmlObject, form, "object", "form");
    check_attr!(failures, HtmlObject, width, "object", "width");
    check_attr!(failures, HtmlObject, height, "object", "height");
    check_attr!(failures, HtmlSource, type_attr, "source", "type");
    check_attr!(failures, HtmlSource, media, "source", "media");
    check_attr!(failures, HtmlSource, src, "source", "src");
    check_attr!(failures, HtmlSource, srcset, "source", "srcset");
    check_attr!(failures, HtmlSource, sizes, "source", "sizes");
    check_attr!(failures, HtmlSource, width, "source", "width");
    check_attr!(failures, HtmlSource, height, "source", "height");
    check_attr!(failures, HtmlImg, src, "img", "src");
    check_attr!(failures, HtmlImg, alt, "img", "alt");
    check_attr!(failures, HtmlImg, width, "img", "width");
    check_attr!(failures, HtmlImg, height, "img", "height");
    check_attr!(failures, HtmlImg, loading, "img", "loading");
    check_attr!(failures, HtmlImg, decoding, "img", "decoding");
    check_attr!(failures, HtmlImg, fetchpriority, "img", "fetchpriority");
    check_attr!(failures, HtmlImg, referrerpolicy, "img", "referrerpolicy");
    check_attr!(failures, HtmlImg, sizes, "img", "sizes");
    check_attr!(failures, HtmlImg, srcset, "img", "srcset");
    check_attr!(failures, HtmlImg, crossorigin, "img", "crossorigin");
    check_attr!(failures, HtmlImg, usemap, "img", "usemap");
    check_attr!(failures, HtmlMap, name, "map", "name");
    check_attr!(failures, HtmlArea, alt, "area", "alt");
    check_attr!(failures, HtmlArea, coords, "area", "coords");
    check_attr!(failures, HtmlArea, shape, "area", "shape");
    check_attr!(failures, HtmlArea, href, "area", "href");
    check_attr!(failures, HtmlArea, target, "area", "target");
    check_attr!(failures, HtmlArea, rel, "area", "rel");
    check_attr!(failures, HtmlArea, ping, "area", "ping");
    check_attr!(failures, HtmlArea, referrerpolicy, "area", "referrerpolicy");
    check_attr!(failures, HtmlArea, media, "area", "media");
    check_attr!(failures, HtmlVideo, src, "video", "src");
    check_attr!(failures, HtmlVideo, poster, "video", "poster");
    check_attr!(failures, HtmlVideo, preload, "video", "preload");
    check_attr!(failures, HtmlVideo, width, "video", "width");
    check_attr!(failures, HtmlVideo, height, "video", "height");
    check_attr!(failures, HtmlVideo, crossorigin, "video", "crossorigin");
    check_attr!(failures, HtmlAudio, src, "audio", "src");
    check_attr!(failures, HtmlAudio, preload, "audio", "preload");
    check_attr!(failures, HtmlAudio, crossorigin, "audio", "crossorigin");
    check_attr!(failures, HtmlTrack, src, "track", "src");
    check_attr!(failures, HtmlTrack, kind, "track", "kind");
    check_attr!(failures, HtmlTrack, srclang, "track", "srclang");
    check_attr!(failures, HtmlTrack, label, "track", "label");
    check_attr!(failures, HtmlSvg, width, "svg", "width");
    check_attr!(failures, HtmlSvg, height, "svg", "height");
    check_attr!(failures, HtmlSvg, view_box, "svg", "viewBox");
    check_attr!(
        failures,
        HtmlSvg,
        preserve_aspect_ratio,
        "svg",
        "preserveAspectRatio"
    );
    check_attr!(failures, HtmlSvg, xmlns, "svg", "xmlns");
    check_attr!(failures, HtmlSvg, version, "svg", "version");
    check_attr!(failures, HtmlForm, action, "form", "action");
    check_attr!(failures, HtmlForm, method, "form", "method");
    check_attr!(failures, HtmlForm, enctype, "form", "enctype");
    check_attr!(failures, HtmlForm, target, "form", "target");
    check_attr!(failures, HtmlForm, autocomplete, "form", "autocomplete");
    check_attr!(failures, HtmlForm, name, "form", "name");
    check_attr!(failures, HtmlForm, accept_charset, "form", "accept-charset");
    check_attr!(failures, HtmlForm, rel, "form", "rel");
    check_attr!(failures, HtmlLabel, for_attr, "label", "for");
    check_attr!(failures, HtmlLabel, form_attr, "label", "form");
    check_attr!(failures, HtmlFieldset, form_attr, "fieldset", "form");
    check_attr!(failures, HtmlFieldset, name, "fieldset", "name");
    check_attr!(failures, HtmlInput, type_attr, "input", "type");
    check_attr!(failures, HtmlInput, name, "input", "name");
    check_attr!(failures, HtmlInput, value, "input", "value");
    check_attr!(failures, HtmlInput, placeholder, "input", "placeholder");
    check_attr!(failures, HtmlInput, maxlength, "input", "maxlength");
    check_attr!(failures, HtmlInput, minlength, "input", "minlength");
    check_attr!(failures, HtmlInput, pattern, "input", "pattern");
    check_attr!(failures, HtmlInput, size, "input", "size");
    check_attr!(failures, HtmlInput, min, "input", "min");
    check_attr!(failures, HtmlInput, max, "input", "max");
    check_attr!(failures, HtmlInput, step, "input", "step");
    check_attr!(failures, HtmlInput, src, "input", "src");
    check_attr!(failures, HtmlInput, alt, "input", "alt");
    check_attr!(failures, HtmlInput, accept, "input", "accept");
    check_attr!(failures, HtmlInput, autocomplete, "input", "autocomplete");
    check_attr!(failures, HtmlInput, form_attr, "input", "form");
    check_attr!(failures, HtmlInput, formaction, "input", "formaction");
    check_attr!(failures, HtmlInput, formenctype, "input", "formenctype");
    check_attr!(failures, HtmlInput, formmethod, "input", "formmethod");
    check_attr!(failures, HtmlInput, formtarget, "input", "formtarget");
    check_attr!(failures, HtmlInput, height, "input", "height");
    check_attr!(failures, HtmlInput, width, "input", "width");
    check_attr!(failures, HtmlInput, list, "input", "list");
    check_attr!(failures, HtmlInput, spellcheck, "input", "spellcheck");
    check_attr!(failures, HtmlInput, popovertarget, "input", "popovertarget");
    check_attr!(
        failures,
        HtmlInput,
        popovertargetaction,
        "input",
        "popovertargetaction"
    );
    check_attr!(failures, HtmlButton, type_attr, "button", "type");
    check_attr!(failures, HtmlButton, form_attr, "button", "form");
    check_attr!(failures, HtmlButton, name, "button", "name");
    check_attr!(failures, HtmlButton, value, "button", "value");
    check_attr!(
        failures,
        HtmlButton,
        popovertarget,
        "button",
        "popovertarget"
    );
    check_attr!(
        failures,
        HtmlButton,
        popovertargetaction,
        "button",
        "popovertargetaction"
    );
    check_attr!(failures, HtmlOutput, for_attr, "output", "for");
    check_attr!(failures, HtmlOutput, form_attr, "output", "form");
    check_attr!(failures, HtmlOutput, name, "output", "name");
    check_attr!(failures, HtmlProgress, value, "progress", "value");
    check_attr!(failures, HtmlProgress, max, "progress", "max");
    check_attr!(failures, HtmlMeter, value, "meter", "value");
    check_attr!(failures, HtmlMeter, min, "meter", "min");
    check_attr!(failures, HtmlMeter, max, "meter", "max");
    check_attr!(failures, HtmlMeter, low, "meter", "low");
    check_attr!(failures, HtmlMeter, high, "meter", "high");
    check_attr!(failures, HtmlMeter, optimum, "meter", "optimum");
    check_attr!(failures, HtmlSelect, name, "select", "name");
    check_attr!(failures, HtmlSelect, size, "select", "size");
    check_attr!(failures, HtmlSelect, form_attr, "select", "form");
    check_attr!(failures, HtmlOptgroup, label, "optgroup", "label");
    check_attr!(failures, HtmlOption, label, "option", "label");
    check_attr!(failures, HtmlOption, value, "option", "value");
    check_attr!(failures, HtmlTextarea, name, "textarea", "name");
    check_attr!(failures, HtmlTextarea, rows, "textarea", "rows");
    check_attr!(failures, HtmlTextarea, cols, "textarea", "cols");
    check_attr!(
        failures,
        HtmlTextarea,
        placeholder,
        "textarea",
        "placeholder"
    );
    check_attr!(failures, HtmlTextarea, maxlength, "textarea", "maxlength");
    check_attr!(failures, HtmlTextarea, minlength, "textarea", "minlength");
    check_attr!(
        failures,
        HtmlTextarea,
        autocomplete,
        "textarea",
        "autocomplete"
    );
    check_attr!(failures, HtmlTextarea, wrap, "textarea", "wrap");
    check_attr!(failures, HtmlTextarea, form_attr, "textarea", "form");
    check_attr!(failures, HtmlTextarea, spellcheck, "textarea", "spellcheck");
    check_attr!(failures, HtmlPre, tabindex, "pre", "tabindex");
    check_attr!(failures, HtmlPre, wrap, "pre", "wrap");
    check_attr!(failures, HtmlPre, name, "pre", "name");
    check_attr!(failures, HtmlPre, cols, "pre", "cols");
    check_attr!(failures, HtmlBlockquote, cite, "blockquote", "cite");
    check_attr!(failures, HtmlOl, type_attr, "ol", "type");
    check_attr!(failures, HtmlOl, start, "ol", "start");
    check_attr!(failures, HtmlLi, value, "li", "value");
    check_attr!(failures, HtmlCanvas, width, "canvas", "width");
    check_attr!(failures, HtmlCanvas, height, "canvas", "height");
    check_attr!(failures, HtmlScript, src, "script", "src");
    check_attr!(failures, HtmlScript, type_attr, "script", "type");
    check_attr!(failures, HtmlScript, integrity, "script", "integrity");
    check_attr!(failures, HtmlScript, crossorigin, "script", "crossorigin");
    check_attr!(failures, HtmlScript, nonce, "script", "nonce");
    check_attr!(
        failures,
        HtmlScript,
        referrerpolicy,
        "script",
        "referrerpolicy"
    );
    check_attr!(failures, HtmlScript, blocking, "script", "blocking");
    check_attr!(failures, HtmlSlot, name, "slot", "name");
    check_attr!(failures, HtmlColgroup, span, "colgroup", "span");
    check_attr!(failures, HtmlCol, span, "col", "span");
    check_attr!(failures, HtmlTd, colspan, "td", "colspan");
    check_attr!(failures, HtmlTd, rowspan, "td", "rowspan");
    check_attr!(failures, HtmlTd, headers, "td", "headers");
    check_attr!(failures, HtmlTh, colspan, "th", "colspan");
    check_attr!(failures, HtmlTh, rowspan, "th", "rowspan");
    check_attr!(failures, HtmlTh, headers, "th", "headers");
    check_attr!(failures, HtmlTh, scope, "th", "scope");
    check_attr!(failures, HtmlTh, abbr, "th", "abbr");
    check_attr!(failures, HtmlA, href, "a", "href");
    check_attr!(failures, HtmlA, target, "a", "target");
    check_attr!(failures, HtmlA, rel, "a", "rel");
    check_attr!(failures, HtmlA, hreflang, "a", "hreflang");
    check_attr!(failures, HtmlA, type_attr, "a", "type");
    check_attr!(failures, HtmlA, ping, "a", "ping");
    check_attr!(failures, HtmlA, referrerpolicy, "a", "referrerpolicy");
    check_attr!(failures, HtmlQ, cite, "q", "cite");
    check_attr!(failures, HtmlAbbr, title_attr, "abbr", "title");
    check_attr!(failures, HtmlData, value, "data", "value");
    check_attr!(failures, HtmlTime, datetime, "time", "datetime");
    check_bool!(failures, HtmlLink, disabled, "link", "disabled");
    check_bool!(
        failures,
        HtmlIframe,
        allowfullscreen,
        "iframe",
        "allowfullscreen"
    );
    check_bool!(
        failures,
        HtmlIframe,
        credentialless,
        "iframe",
        "credentialless"
    );
    check_bool!(failures, HtmlImg, ismap, "img", "ismap");
    check_bool!(failures, HtmlArea, download, "area", "download");
    check_bool!(failures, HtmlVideo, controls, "video", "controls");
    check_bool!(failures, HtmlVideo, autoplay, "video", "autoplay");
    check_bool!(failures, HtmlVideo, loop_attr, "video", "loop");
    check_bool!(failures, HtmlVideo, muted, "video", "muted");
    check_bool!(failures, HtmlVideo, playsinline, "video", "playsinline");
    check_bool!(failures, HtmlAudio, controls, "audio", "controls");
    check_bool!(failures, HtmlAudio, autoplay, "audio", "autoplay");
    check_bool!(failures, HtmlAudio, loop_attr, "audio", "loop");
    check_bool!(failures, HtmlAudio, muted, "audio", "muted");
    check_bool!(failures, HtmlTrack, default_attr, "track", "default");
    check_bool!(failures, HtmlForm, novalidate, "form", "novalidate");
    check_bool!(failures, HtmlFieldset, disabled, "fieldset", "disabled");
    check_bool!(failures, HtmlInput, required, "input", "required");
    check_bool!(failures, HtmlInput, disabled, "input", "disabled");
    check_bool!(failures, HtmlInput, readonly, "input", "readonly");
    check_bool!(failures, HtmlInput, checked, "input", "checked");
    check_bool!(failures, HtmlInput, autofocus, "input", "autofocus");
    check_bool!(
        failures,
        HtmlInput,
        formnovalidate,
        "input",
        "formnovalidate"
    );
    check_bool!(failures, HtmlInput, multiple, "input", "multiple");
    check_bool!(failures, HtmlButton, disabled, "button", "disabled");
    check_bool!(failures, HtmlButton, autofocus, "button", "autofocus");
    check_bool!(failures, HtmlSelect, required, "select", "required");
    check_bool!(failures, HtmlSelect, disabled, "select", "disabled");
    check_bool!(failures, HtmlSelect, multiple, "select", "multiple");
    check_bool!(failures, HtmlSelect, autofocus, "select", "autofocus");
    check_bool!(failures, HtmlOptgroup, disabled, "optgroup", "disabled");
    check_bool!(failures, HtmlOption, disabled, "option", "disabled");
    check_bool!(failures, HtmlOption, selected, "option", "selected");
    check_bool!(failures, HtmlTextarea, required, "textarea", "required");
    check_bool!(failures, HtmlTextarea, disabled, "textarea", "disabled");
    check_bool!(failures, HtmlTextarea, readonly, "textarea", "readonly");
    check_bool!(failures, HtmlTextarea, autofocus, "textarea", "autofocus");
    check_bool!(failures, HtmlPre, autofocus, "pre", "autofocus");
    check_bool!(failures, HtmlOl, reversed, "ol", "reversed");
    check_bool!(failures, HtmlDetails, open_attr, "details", "open");
    check_bool!(failures, HtmlDialog, open_attr, "dialog", "open");
    check_bool!(failures, HtmlScript, async_attr, "script", "async");
    check_bool!(failures, HtmlScript, defer_attr, "script", "defer");
    check_bool!(failures, HtmlScript, nomodule, "script", "nomodule");
    check_bool!(failures, HtmlA, download, "a", "download");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
