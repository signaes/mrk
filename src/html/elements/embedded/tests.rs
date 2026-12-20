use super::*;

#[test]
fn picture_element() {
    assert_eq!(picture().render(), "<picture></picture>");
}

#[test]
fn source_attrs() {
    assert_eq!(
        source().type_attr("image/webp").render(),
        r#"<source type="image/webp">"#
    );
    assert_eq!(
        source().media("(min-width: 800px)").render(),
        r#"<source media="(min-width: 800px)">"#
    );
    assert_eq!(
        source().src("img.jpg").render(),
        r#"<source src="img.jpg">"#
    );
    assert_eq!(
        source().srcset("img.webp").render(),
        r#"<source srcset="img.webp">"#
    );
    assert_eq!(
        source().sizes("100vw").render(),
        r#"<source sizes="100vw">"#
    );
    assert_eq!(source().width("640").render(), r#"<source width="640">"#);
    assert_eq!(source().height("480").render(), r#"<source height="480">"#);
}

#[test]
fn img_attrs() {
    assert_eq!(img().src("photo.jpg").render(), r#"<img src="photo.jpg">"#);
    assert_eq!(img().alt("Photo").render(), r#"<img alt="Photo">"#);
    assert_eq!(img().width("100").render(), r#"<img width="100">"#);
    assert_eq!(img().height("200").render(), r#"<img height="200">"#);
    assert_eq!(img().loading("lazy").render(), r#"<img loading="lazy">"#);
    assert_eq!(
        img().decoding("async").render(),
        r#"<img decoding="async">"#
    );
    assert_eq!(
        img().fetchpriority("high").render(),
        r#"<img fetchpriority="high">"#
    );
    assert_eq!(
        img().referrerpolicy("no-referrer").render(),
        r#"<img referrerpolicy="no-referrer">"#
    );
    assert_eq!(img().sizes("100vw").render(), r#"<img sizes="100vw">"#);
    assert_eq!(
        img().srcset("img.webp").render(),
        r#"<img srcset="img.webp">"#
    );
    assert_eq!(
        img().crossorigin("anonymous").render(),
        r#"<img crossorigin="anonymous">"#
    );
    assert_eq!(img().usemap("#map").render(), r##"<img usemap="#map">"##);
}

#[test]
fn img_boolean_attrs_table() {
    let cases = [("ismap", img().ismap().render(), r#"<img ismap>"#)];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn iframe_attrs() {
    assert_eq!(
        iframe().src("page.html").render(),
        r#"<iframe src="page.html"></iframe>"#
    );
    assert_eq!(
        iframe().srcdoc("hello").render(),
        r#"<iframe srcdoc="hello"></iframe>"#
    );
    assert_eq!(
        iframe().name("frame").render(),
        r#"<iframe name="frame"></iframe>"#
    );
    assert_eq!(
        iframe().width("300").render(),
        r#"<iframe width="300"></iframe>"#
    );
    assert_eq!(
        iframe().height("200").render(),
        r#"<iframe height="200"></iframe>"#
    );
    assert_eq!(
        iframe().loading("lazy").render(),
        r#"<iframe loading="lazy"></iframe>"#
    );
    assert_eq!(
        iframe().referrerpolicy("no-referrer").render(),
        r#"<iframe referrerpolicy="no-referrer"></iframe>"#
    );
    assert_eq!(
        iframe().sandbox("allow-scripts").render(),
        r#"<iframe sandbox="allow-scripts"></iframe>"#
    );
    assert_eq!(
        iframe().allow("camera").render(),
        r#"<iframe allow="camera"></iframe>"#
    );
    assert_eq!(
        iframe().csp("default-src 'self'").render(),
        r#"<iframe csp="default-src 'self'"></iframe>"#
    );
}

#[test]
fn iframe_boolean_attrs_table() {
    let cases = [
        (
            "allowfullscreen",
            iframe().allowfullscreen().render(),
            r#"<iframe allowfullscreen></iframe>"#,
        ),
        (
            "credentialless",
            iframe().credentialless().render(),
            r#"<iframe credentialless></iframe>"#,
        ),
    ];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn embed_attrs() {
    assert_eq!(
        embed().src("plugin.swf").render(),
        r#"<embed src="plugin.swf">"#
    );
    assert_eq!(
        embed().type_attr("application/pdf").render(),
        r#"<embed type="application/pdf">"#
    );
    assert_eq!(embed().width("400").render(), r#"<embed width="400">"#);
    assert_eq!(embed().height("300").render(), r#"<embed height="300">"#);
}

#[test]
fn object_attrs() {
    assert_eq!(
        object().data("file.swf").render(),
        r#"<object data="file.swf"></object>"#
    );
    assert_eq!(
        object().type_attr("application/pdf").render(),
        r#"<object type="application/pdf"></object>"#
    );
    assert_eq!(
        object().name("obj").render(),
        r#"<object name="obj"></object>"#
    );
    assert_eq!(
        object().form("myform").render(),
        r#"<object form="myform"></object>"#
    );
    assert_eq!(
        object().width("400").render(),
        r#"<object width="400"></object>"#
    );
    assert_eq!(
        object().height("300").render(),
        r#"<object height="300"></object>"#
    );
}

#[test]
fn video_attrs() {
    assert_eq!(
        video().src("vid.mp4").render(),
        r#"<video src="vid.mp4"></video>"#
    );
    assert_eq!(
        video().poster("thumb.jpg").render(),
        r#"<video poster="thumb.jpg"></video>"#
    );
    assert_eq!(
        video().preload("auto").render(),
        r#"<video preload="auto"></video>"#
    );
    assert_eq!(
        video().width("640").render(),
        r#"<video width="640"></video>"#
    );
    assert_eq!(
        video().height("480").render(),
        r#"<video height="480"></video>"#
    );
    assert_eq!(
        video().crossorigin("anonymous").render(),
        r#"<video crossorigin="anonymous"></video>"#
    );
}

#[test]
fn video_boolean_attrs_table() {
    let cases = [
        (
            "controls",
            video().controls().render(),
            r#"<video controls></video>"#,
        ),
        (
            "autoplay",
            video().autoplay().render(),
            r#"<video autoplay></video>"#,
        ),
        (
            "loop",
            video().loop_attr().render(),
            r#"<video loop></video>"#,
        ),
        (
            "muted",
            video().muted().render(),
            r#"<video muted></video>"#,
        ),
        (
            "playsinline",
            video().playsinline().render(),
            r#"<video playsinline></video>"#,
        ),
    ];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn audio_attrs() {
    assert_eq!(
        audio().src("sound.mp3").render(),
        r#"<audio src="sound.mp3"></audio>"#
    );
    assert_eq!(
        audio().preload("auto").render(),
        r#"<audio preload="auto"></audio>"#
    );
    assert_eq!(
        audio().crossorigin("anonymous").render(),
        r#"<audio crossorigin="anonymous"></audio>"#
    );
}

#[test]
fn audio_boolean_attrs_table() {
    let cases = [
        (
            "controls",
            audio().controls().render(),
            r#"<audio controls></audio>"#,
        ),
        (
            "autoplay",
            audio().autoplay().render(),
            r#"<audio autoplay></audio>"#,
        ),
        (
            "loop",
            audio().loop_attr().render(),
            r#"<audio loop></audio>"#,
        ),
        (
            "muted",
            audio().muted().render(),
            r#"<audio muted></audio>"#,
        ),
    ];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn track_attrs() {
    assert_eq!(
        track().src("subs.vtt").render(),
        r#"<track src="subs.vtt">"#
    );
    assert_eq!(
        track().kind("subtitles").render(),
        r#"<track kind="subtitles">"#
    );
    assert_eq!(track().srclang("en").render(), r#"<track srclang="en">"#);
    assert_eq!(
        track().label("English").render(),
        r#"<track label="English">"#
    );
}

#[test]
fn track_boolean_attrs_table() {
    let cases = [(
        "default",
        track().default_attr().render(),
        r#"<track default>"#,
    )];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}

#[test]
fn map_attrs() {
    assert_eq!(map().name("mymap").render(), r#"<map name="mymap"></map>"#);
}

#[test]
fn area_attrs() {
    assert_eq!(area().alt("Click").render(), r#"<area alt="Click">"#);
    assert_eq!(
        area().coords("0,0,100,100").render(),
        r#"<area coords="0,0,100,100">"#
    );
    assert_eq!(area().shape("rect").render(), r#"<area shape="rect">"#);
    assert_eq!(area().href("/link").render(), r#"<area href="/link">"#);
    assert_eq!(
        area().target("_blank").render(),
        r#"<area target="_blank">"#
    );
    assert_eq!(area().rel("noopener").render(), r#"<area rel="noopener">"#);
    assert_eq!(area().ping("/track").render(), r#"<area ping="/track">"#);
    assert_eq!(
        area().referrerpolicy("no-referrer").render(),
        r#"<area referrerpolicy="no-referrer">"#
    );
    assert_eq!(area().media("screen").render(), r#"<area media="screen">"#);
}

#[test]
fn area_boolean_attrs_table() {
    let cases = [("download", area().download().render(), r#"<area download>"#)];
    for (name, actual, expected) in cases {
        assert_eq!(actual, expected, "case: {name}");
    }
}
