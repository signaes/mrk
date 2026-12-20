use super::*;

#[test]
fn body_element() {
    assert_eq!(body().render(), "<body></body>");
}

#[test]
fn article_element() {
    assert_eq!(article().render(), "<article></article>");
}

#[test]
fn section_element() {
    assert_eq!(section().render(), "<section></section>");
}

#[test]
fn nav_element() {
    assert_eq!(nav().render(), "<nav></nav>");
}

#[test]
fn aside_element() {
    assert_eq!(aside().render(), "<aside></aside>");
}

#[test]
fn heading_elements() {
    assert_eq!(h1().render(), "<h1></h1>");
    assert_eq!(h2().render(), "<h2></h2>");
    assert_eq!(h3().render(), "<h3></h3>");
    assert_eq!(h4().render(), "<h4></h4>");
    assert_eq!(h5().render(), "<h5></h5>");
    assert_eq!(h6().render(), "<h6></h6>");
}

#[test]
fn header_element() {
    assert_eq!(header().render(), "<header></header>");
}

#[test]
fn footer_element() {
    assert_eq!(footer().render(), "<footer></footer>");
}

#[test]
fn address_element() {
    assert_eq!(address().render(), "<address></address>");
}

#[test]
fn main_element() {
    assert_eq!(main().render(), "<main></main>");
}

#[test]
fn search_element() {
    assert_eq!(search().render(), "<search></search>");
}

#[test]
fn hgroup_element() {
    assert_eq!(hgroup().render(), "<hgroup></hgroup>");
}
