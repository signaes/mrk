//! SVG font elements. Used only when authoring complete SVG fonts;
//! most usage of text in SVG reverts to the `<text>` element with
//! system fonts.

use super::macros::{define_svg_element, factory};

define_svg_element!(
    SvgFont,
    "font",
    horiz_adv_x(
        "horiz-adv-x",
        r#"Default horizontal advance for glyphs without an explicit value."#
    ),
    horiz_origin_x(
        "horiz-origin-x",
        r#"X-coordinate of the horizontal origin in user units."#
    ),
    horiz_origin_y(
        "horiz-origin-y",
        r#"Y-coordinate of the horizontal origin in user units."#
    ),
    vert_adv_y(
        "vert-adv-y",
        r#"Default vertical advance for vertical text."#
    ),
    vert_origin_x(
        "vert-origin-x",
        r#"X-coordinate of the vertical origin in user units."#
    ),
    vert_origin_y(
        "vert-origin-y",
        r#"Y-coordinate of the vertical origin in user units."#
    )
);

define_svg_element!(
    SvgFontFace,
    "font-face",
    font_family(
        "font-family",
        r#"Font family name (e.g. `Verdana` or custom identifier)."#
    ),
    font_size("font-size", r#"Default glyph size (a `<length>`)."#),
    font_style("font-style", r#"Style: `normal`, `italic`, `oblique`."#),
    font_weight(
        "font-weight",
        r#"Weight: `normal`, `bold`, or a numeric value 100..1000."#
    ),
    units_per_em(
        "units-per-em",
        r#"Number of units per em-square (commonly `1000` or `2048`)."#
    ),
    underline_position(
        "underline-position",
        r#"Y-offset of the underline line below the baseline."#
    ),
    underline_thickness(
        "underline-thickness",
        r#"Thickness of the underline stroke."#
    ),
    overline_position(
        "overline-position",
        r#"Y-offset of the overline line above the baseline."#
    ),
    overline_thickness("overline-thickness", r#"Thickness of the overline stroke."#),
    strike_through_position(
        "strike-through-position",
        r#"Y-offset of the strike-through line."#
    ),
    strike_through_thickness(
        "strike-through-thickness",
        r#"Thickness of the strike-through stroke."#
    ),
    ascent(
        "ascent",
        r#"Distance from the baseline to the top of the em-square."#
    ),
    descent(
        "descent",
        r#"Distance from the baseline to the bottom of the em-square."#
    )
);

define_svg_element!(SvgFontFaceSrc, "font-face-src");

define_svg_element!(
    SvgFontFaceUri,
    "font-face-uri",
    href("href", r#"URL of the referenced font."#)
);

define_svg_element!(SvgFontFaceFormat, "font-face-format");

define_svg_element!(
    SvgFontFaceName,
    "font-face-name",
    name(
        "name",
        r#"Name referencing a local font installed on the user agent."#
    )
);

define_svg_element!(
    SvgMissingGlyph,
    "missing-glyph",
    d("d", r#"Path data for the missing-glyph shape."#),
    horiz_adv_x(
        "horiz-adv-x",
        r#"Horizontal advance for the missing glyph."#
    ),
    vert_adv_y("vert-adv-y", r#"Vertical advance for the missing glyph."#)
);

define_svg_element!(
    SvgGlyph,
    "glyph",
    unicode("unicode", r#"Unicode code point(s) this glyph represents."#),
    glyph_name("glyph-name", r#"Name of the glyph for `<use>` references."#),
    d("d", r#"Path data for the glyph's outline."#),
    horiz_adv_x(
        "horiz-adv-x",
        r#"Horizontal advance for this glyph (overrides the font default)."#
    ),
    vert_adv_y("vert-adv-y", r#"Vertical advance for this glyph."#),
    arabic_form(
        "arabic-form",
        r#"Arabic form: `initial`, `medial`, `terminal`, `isolated`."#
    ),
    orientation(
        "orientation",
        r#"Orientation: `h` (horizontal) or `v` (vertical)."#
    ),
    lang(
        "lang",
        r#"Language tag for the glyph (used for hinting sources)."#
    )
);

define_svg_element!(
    SvgHKern,
    "hkern",
    k1(
        "k1",
        r#"First glyph (`<glyph-name>` or `Unicode-range`) for kerning pair."#
    ),
    k2("k2", r#"Second glyph for kerning pair."#),
    k3(
        "k3",
        r#"Adjustment value added to k2's advance (kerning amount)."#
    ),
    k4("k4", r#"Optional second adjustment for orthogonal axis."#),
    u1("u1", r#"Starting Unicode range for the first glyph."#),
    u2("u2", r#"Starting Unicode range for the second glyph."#),
    g1("g1", r#"Starting glyph range for the first glyph."#),
    g2("g2", r#"Starting glyph range for the second glyph."#)
);

define_svg_element!(
    SvgVKern,
    "vkern",
    k1("k1", r#"First glyph for vertical kerning pair."#),
    k2("k2", r#"Second glyph for vertical kerning pair."#),
    k3("k3", r#"Vertical kerning amount."#),
    k4("k4", r#"Optional horizontal adjustment."#),
    u1("u1", r#"Starting Unicode range for the first glyph."#),
    u2("u2", r#"Starting Unicode range for the second glyph."#),
    g1("g1", r#"Starting glyph range for the first glyph."#),
    g2("g2", r#"Starting glyph range for the second glyph."#)
);

factory!(
    /// Create a new [`SvgFont`] element (`<font>`).
    font,
    SvgFont
);
factory!(
    /// Create a new [`SvgFontFace`] element (`<font-face>`).
    font_face,
    SvgFontFace
);
factory!(
    /// Create a new [`SvgFontFaceSrc`] element (`<font-face-src>`).
    font_face_src,
    SvgFontFaceSrc
);
factory!(
    /// Create a new [`SvgFontFaceUri`] element (`<font-face-uri>`).
    font_face_uri,
    SvgFontFaceUri
);
factory!(
    /// Create a new [`SvgFontFaceFormat`] element (`<font-face-format>`).
    font_face_format,
    SvgFontFaceFormat
);
factory!(
    /// Create a new [`SvgFontFaceName`] element (`<font-face-name>`).
    font_face_name,
    SvgFontFaceName
);
factory!(
    /// Create a new [`SvgMissingGlyph`] element (`<missing-glyph>`).
    missing_glyph,
    SvgMissingGlyph
);
factory!(
    /// Create a new [`SvgGlyph`] element (`<glyph>`).
    glyph,
    SvgGlyph
);
factory!(
    /// Create a new [`SvgHKern`] element (`<hkern>`).
    hkern,
    SvgHKern
);
factory!(
    /// Create a new [`SvgVKern`] element (`<vkern>`).
    vkern,
    SvgVKern
);

#[cfg(test)]
mod tests;
