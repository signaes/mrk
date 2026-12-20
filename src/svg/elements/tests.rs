use super::*;

fn is_void(tag: &str) -> bool {
    let _ = tag;
    false
}

fn expected_attr(tag: &str, attr: &str) -> String {
    if is_void(tag) {
        format!("<{tag} {attr}=\"v\">")
    } else {
        format!("<{tag} {attr}=\"v\"></{tag}>")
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

#[test]
fn every_generated_attribute_method_renders_its_attribute() {
    let mut failures = Vec::new();
    check_attr!(
        failures,
        SvgAnimate,
        attribute_name,
        "animate",
        "attributeName"
    );
    check_attr!(
        failures,
        SvgAnimate,
        attribute_type,
        "animate",
        "attributeType"
    );
    check_attr!(failures, SvgAnimate, from_attr, "animate", "from");
    check_attr!(failures, SvgAnimate, to_attr, "animate", "to");
    check_attr!(failures, SvgAnimate, by_attr, "animate", "by");
    check_attr!(failures, SvgAnimate, values, "animate", "values");
    check_attr!(failures, SvgAnimate, key_times, "animate", "keyTimes");
    check_attr!(failures, SvgAnimate, key_splines, "animate", "keySplines");
    check_attr!(failures, SvgAnimate, calc_mode, "animate", "calcMode");
    check_attr!(failures, SvgAnimate, dur, "animate", "dur");
    check_attr!(failures, SvgAnimate, begin, "animate", "begin");
    check_attr!(failures, SvgAnimate, end, "animate", "end");
    check_attr!(failures, SvgAnimate, min, "animate", "min");
    check_attr!(failures, SvgAnimate, max, "animate", "max");
    check_attr!(failures, SvgAnimate, restart_attr, "animate", "restart");
    check_attr!(failures, SvgAnimate, repeat_count, "animate", "repeatCount");
    check_attr!(failures, SvgAnimate, repeat_dur, "animate", "repeatDur");
    check_attr!(failures, SvgAnimate, fill_attr, "animate", "fill");
    check_attr!(
        failures,
        SvgAnimate,
        accumulate_attr,
        "animate",
        "accumulate"
    );
    check_attr!(failures, SvgAnimate, additive_attr, "animate", "additive");
    check_attr!(failures, SvgAnimate, auto_reverse, "animate", "autoReverse");
    check_attr!(failures, SvgAnimate, begin_offset, "animate", "beginOffset");
    check_attr!(failures, SvgSet, attribute_name, "set", "attributeName");
    check_attr!(failures, SvgSet, attribute_type, "set", "attributeType");
    check_attr!(failures, SvgSet, to_attr, "set", "to");
    check_attr!(failures, SvgSet, begin, "set", "begin");
    check_attr!(failures, SvgSet, end, "set", "end");
    check_attr!(failures, SvgSet, dur, "set", "dur");
    check_attr!(failures, SvgSet, fill_attr, "set", "fill");
    check_attr!(
        failures,
        SvgAnimateTransform,
        attribute_name,
        "animateTransform",
        "attributeName"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        attribute_type,
        "animateTransform",
        "attributeType"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        type_attr,
        "animateTransform",
        "type"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        from_attr,
        "animateTransform",
        "from"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        to_attr,
        "animateTransform",
        "to"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        by_attr,
        "animateTransform",
        "by"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        values,
        "animateTransform",
        "values"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        key_times,
        "animateTransform",
        "keyTimes"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        key_splines,
        "animateTransform",
        "keySplines"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        calc_mode,
        "animateTransform",
        "calcMode"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        dur,
        "animateTransform",
        "dur"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        begin,
        "animateTransform",
        "begin"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        end,
        "animateTransform",
        "end"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        repeat_count,
        "animateTransform",
        "repeatCount"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        repeat_dur,
        "animateTransform",
        "repeatDur"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        fill_attr,
        "animateTransform",
        "fill"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        additive_attr,
        "animateTransform",
        "additive"
    );
    check_attr!(
        failures,
        SvgAnimateTransform,
        accumulate_attr,
        "animateTransform",
        "accumulate"
    );
    check_attr!(failures, SvgAnimateMotion, path, "animateMotion", "path");
    check_attr!(
        failures,
        SvgAnimateMotion,
        rotate,
        "animateMotion",
        "rotate"
    );
    check_attr!(
        failures,
        SvgAnimateMotion,
        from_attr,
        "animateMotion",
        "from"
    );
    check_attr!(failures, SvgAnimateMotion, to_attr, "animateMotion", "to");
    check_attr!(failures, SvgAnimateMotion, by_attr, "animateMotion", "by");
    check_attr!(failures, SvgAnimateMotion, dur, "animateMotion", "dur");
    check_attr!(failures, SvgAnimateMotion, begin, "animateMotion", "begin");
    check_attr!(failures, SvgAnimateMotion, end, "animateMotion", "end");
    check_attr!(
        failures,
        SvgAnimateMotion,
        repeat_count,
        "animateMotion",
        "repeatCount"
    );
    check_attr!(
        failures,
        SvgAnimateMotion,
        repeat_dur,
        "animateMotion",
        "repeatDur"
    );
    check_attr!(
        failures,
        SvgAnimateMotion,
        fill_attr,
        "animateMotion",
        "fill"
    );
    check_attr!(
        failures,
        SvgAnimateMotion,
        additive_attr,
        "animateMotion",
        "additive"
    );
    check_attr!(
        failures,
        SvgAnimateMotion,
        accumulate_attr,
        "animateMotion",
        "accumulate"
    );
    check_attr!(
        failures,
        SvgAnimateMotion,
        calc_mode,
        "animateMotion",
        "calcMode"
    );
    check_attr!(
        failures,
        SvgAnimateMotion,
        key_times,
        "animateMotion",
        "keyTimes"
    );
    check_attr!(
        failures,
        SvgAnimateMotion,
        key_splines,
        "animateMotion",
        "keySplines"
    );
    check_attr!(
        failures,
        SvgAnimateMotion,
        key_points,
        "animateMotion",
        "keyPoints"
    );
    check_attr!(failures, SvgSvg, x, "svg", "x");
    check_attr!(failures, SvgSvg, y, "svg", "y");
    check_attr!(failures, SvgSvg, width, "svg", "width");
    check_attr!(failures, SvgSvg, height, "svg", "height");
    check_attr!(failures, SvgSvg, view_box, "svg", "viewBox");
    check_attr!(
        failures,
        SvgSvg,
        preserve_aspect_ratio,
        "svg",
        "preserveAspectRatio"
    );
    check_attr!(failures, SvgSvg, xmlns, "svg", "xmlns");
    check_attr!(failures, SvgSvg, version, "svg", "version");
    check_attr!(failures, SvgSymbol, x, "symbol", "x");
    check_attr!(failures, SvgSymbol, y, "symbol", "y");
    check_attr!(failures, SvgSymbol, width, "symbol", "width");
    check_attr!(failures, SvgSymbol, height, "symbol", "height");
    check_attr!(failures, SvgSymbol, ref_x, "symbol", "refX");
    check_attr!(failures, SvgSymbol, ref_y, "symbol", "refY");
    check_attr!(failures, SvgSymbol, ref_width, "symbol", "refWidth");
    check_attr!(failures, SvgSymbol, ref_height, "symbol", "refHeight");
    check_attr!(
        failures,
        SvgSymbol,
        preserve_aspect_ratio,
        "symbol",
        "preserveAspectRatio"
    );
    check_attr!(failures, SvgSymbol, view_box, "symbol", "viewBox");
    check_attr!(failures, SvgUse, href, "use", "href");
    check_attr!(failures, SvgUse, xlink_href, "use", "xlink:href");
    check_attr!(failures, SvgUse, x, "use", "x");
    check_attr!(failures, SvgUse, y, "use", "y");
    check_attr!(failures, SvgUse, width, "use", "width");
    check_attr!(failures, SvgUse, height, "use", "height");
    check_attr!(failures, SvgA, href, "a", "href");
    check_attr!(failures, SvgA, xlink_href, "a", "xlink:href");
    check_attr!(failures, SvgA, target, "a", "target");
    check_attr!(failures, SvgA, download, "a", "download");
    check_attr!(
        failures,
        SvgSwitch,
        required_features,
        "switch",
        "requiredFeatures"
    );
    check_attr!(
        failures,
        SvgSwitch,
        required_extensions,
        "switch",
        "requiredExtensions"
    );
    check_attr!(
        failures,
        SvgSwitch,
        system_language,
        "switch",
        "systemLanguage"
    );
    check_attr!(failures, SvgMarker, ref_x, "marker", "refX");
    check_attr!(failures, SvgMarker, ref_y, "marker", "refY");
    check_attr!(failures, SvgMarker, marker_units, "marker", "markerUnits");
    check_attr!(failures, SvgMarker, marker_width, "marker", "markerWidth");
    check_attr!(failures, SvgMarker, marker_height, "marker", "markerHeight");
    check_attr!(failures, SvgMarker, orient, "marker", "orient");
    check_attr!(
        failures,
        SvgMarker,
        preserve_aspect_ratio,
        "marker",
        "preserveAspectRatio"
    );
    check_attr!(failures, SvgMarker, view_box, "marker", "viewBox");
    check_attr!(failures, SvgForeignObject, x, "foreignObject", "x");
    check_attr!(failures, SvgForeignObject, y, "foreignObject", "y");
    check_attr!(failures, SvgForeignObject, width, "foreignObject", "width");
    check_attr!(
        failures,
        SvgForeignObject,
        height,
        "foreignObject",
        "height"
    );
    check_attr!(failures, SvgFeBlend, in_, "feBlend", "in");
    check_attr!(failures, SvgFeBlend, in2, "feBlend", "in2");
    check_attr!(failures, SvgFeBlend, mode, "feBlend", "mode");
    check_attr!(failures, SvgFeBlend, result, "feBlend", "result");
    check_attr!(failures, SvgFeColorMatrix, in_, "feColorMatrix", "in");
    check_attr!(
        failures,
        SvgFeColorMatrix,
        type_attr,
        "feColorMatrix",
        "type"
    );
    check_attr!(
        failures,
        SvgFeColorMatrix,
        values,
        "feColorMatrix",
        "values"
    );
    check_attr!(
        failures,
        SvgFeColorMatrix,
        result,
        "feColorMatrix",
        "result"
    );
    check_attr!(
        failures,
        SvgFeComponentTransfer,
        in_,
        "feComponentTransfer",
        "in"
    );
    check_attr!(
        failures,
        SvgFeComponentTransfer,
        result,
        "feComponentTransfer",
        "result"
    );
    check_attr!(failures, SvgFeComposite, in_, "feComposite", "in");
    check_attr!(failures, SvgFeComposite, in2, "feComposite", "in2");
    check_attr!(
        failures,
        SvgFeComposite,
        operator,
        "feComposite",
        "operator"
    );
    check_attr!(failures, SvgFeComposite, k1, "feComposite", "k1");
    check_attr!(failures, SvgFeComposite, k2, "feComposite", "k2");
    check_attr!(failures, SvgFeComposite, k3, "feComposite", "k3");
    check_attr!(failures, SvgFeComposite, k4, "feComposite", "k4");
    check_attr!(failures, SvgFeComposite, result, "feComposite", "result");
    check_attr!(failures, SvgFeConvolveMatrix, in_, "feConvolveMatrix", "in");
    check_attr!(
        failures,
        SvgFeConvolveMatrix,
        kernel_matrix,
        "feConvolveMatrix",
        "kernelMatrix"
    );
    check_attr!(
        failures,
        SvgFeConvolveMatrix,
        divisor,
        "feConvolveMatrix",
        "divisor"
    );
    check_attr!(
        failures,
        SvgFeConvolveMatrix,
        bias,
        "feConvolveMatrix",
        "bias"
    );
    check_attr!(
        failures,
        SvgFeConvolveMatrix,
        target_x,
        "feConvolveMatrix",
        "targetX"
    );
    check_attr!(
        failures,
        SvgFeConvolveMatrix,
        target_y,
        "feConvolveMatrix",
        "targetY"
    );
    check_attr!(
        failures,
        SvgFeConvolveMatrix,
        edge_mode,
        "feConvolveMatrix",
        "edgeMode"
    );
    check_attr!(
        failures,
        SvgFeConvolveMatrix,
        kernel_unit_length,
        "feConvolveMatrix",
        "kernelUnitLength"
    );
    check_attr!(
        failures,
        SvgFeConvolveMatrix,
        preserve_alpha,
        "feConvolveMatrix",
        "preserveAlpha"
    );
    check_attr!(
        failures,
        SvgFeConvolveMatrix,
        order,
        "feConvolveMatrix",
        "order"
    );
    check_attr!(
        failures,
        SvgFeConvolveMatrix,
        result,
        "feConvolveMatrix",
        "result"
    );
    check_attr!(failures, SvgFilter, x, "filter", "x");
    check_attr!(failures, SvgFilter, y, "filter", "y");
    check_attr!(failures, SvgFilter, width, "filter", "width");
    check_attr!(failures, SvgFilter, height, "filter", "height");
    check_attr!(failures, SvgFilter, filter_units, "filter", "filterUnits");
    check_attr!(
        failures,
        SvgFilter,
        primitive_units,
        "filter",
        "primitiveUnits"
    );
    check_attr!(
        failures,
        SvgFeDisplacementMap,
        in_,
        "feDisplacementMap",
        "in"
    );
    check_attr!(
        failures,
        SvgFeDisplacementMap,
        in2,
        "feDisplacementMap",
        "in2"
    );
    check_attr!(
        failures,
        SvgFeDisplacementMap,
        scale,
        "feDisplacementMap",
        "scale"
    );
    check_attr!(
        failures,
        SvgFeDisplacementMap,
        x_channel_selector,
        "feDisplacementMap",
        "xChannelSelector"
    );
    check_attr!(
        failures,
        SvgFeDisplacementMap,
        y_channel_selector,
        "feDisplacementMap",
        "yChannelSelector"
    );
    check_attr!(
        failures,
        SvgFeDisplacementMap,
        result,
        "feDisplacementMap",
        "result"
    );
    check_attr!(failures, SvgFeFlood, flood_color, "feFlood", "flood-color");
    check_attr!(
        failures,
        SvgFeFlood,
        flood_opacity,
        "feFlood",
        "flood-opacity"
    );
    check_attr!(failures, SvgFeFlood, result, "feFlood", "result");
    check_attr!(failures, SvgFeGaussianBlur, in_, "feGaussianBlur", "in");
    check_attr!(
        failures,
        SvgFeGaussianBlur,
        std_deviation,
        "feGaussianBlur",
        "stdDeviation"
    );
    check_attr!(
        failures,
        SvgFeGaussianBlur,
        edge_mode,
        "feGaussianBlur",
        "edgeMode"
    );
    check_attr!(
        failures,
        SvgFeGaussianBlur,
        result,
        "feGaussianBlur",
        "result"
    );
    check_attr!(failures, SvgFeImage, href, "feImage", "href");
    check_attr!(failures, SvgFeImage, result, "feImage", "result");
    check_attr!(
        failures,
        SvgFeImage,
        preserve_aspect_ratio,
        "feImage",
        "preserveAspectRatio"
    );
    check_attr!(failures, SvgFeMerge, result, "feMerge", "result");
    check_attr!(failures, SvgFeMergeNode, in_, "feMergeNode", "in");
    check_attr!(failures, SvgFeMorphology, in_, "feMorphology", "in");
    check_attr!(
        failures,
        SvgFeMorphology,
        operator,
        "feMorphology",
        "operator"
    );
    check_attr!(failures, SvgFeMorphology, radius, "feMorphology", "radius");
    check_attr!(failures, SvgFeMorphology, result, "feMorphology", "result");
    check_attr!(failures, SvgFeOffset, in_, "feOffset", "in");
    check_attr!(failures, SvgFeOffset, dx, "feOffset", "dx");
    check_attr!(failures, SvgFeOffset, dy, "feOffset", "dy");
    check_attr!(failures, SvgFeOffset, result, "feOffset", "result");
    check_attr!(failures, SvgFeTile, in_, "feTile", "in");
    check_attr!(failures, SvgFeTile, result, "feTile", "result");
    check_attr!(
        failures,
        SvgFeTurbulence,
        base_frequency,
        "feTurbulence",
        "baseFrequency"
    );
    check_attr!(
        failures,
        SvgFeTurbulence,
        num_octaves,
        "feTurbulence",
        "numOctaves"
    );
    check_attr!(failures, SvgFeTurbulence, seed, "feTurbulence", "seed");
    check_attr!(
        failures,
        SvgFeTurbulence,
        stitch_tiles,
        "feTurbulence",
        "stitchTiles"
    );
    check_attr!(failures, SvgFeTurbulence, type_attr, "feTurbulence", "type");
    check_attr!(failures, SvgFeTurbulence, result, "feTurbulence", "result");
    check_attr!(
        failures,
        SvgFeDiffuseLighting,
        in_,
        "feDiffuseLighting",
        "in"
    );
    check_attr!(
        failures,
        SvgFeDiffuseLighting,
        surface_scale,
        "feDiffuseLighting",
        "surfaceScale"
    );
    check_attr!(
        failures,
        SvgFeDiffuseLighting,
        diffuse_constant,
        "feDiffuseLighting",
        "diffuseConstant"
    );
    check_attr!(
        failures,
        SvgFeDiffuseLighting,
        kernel_unit_length,
        "feDiffuseLighting",
        "kernelUnitLength"
    );
    check_attr!(
        failures,
        SvgFeDiffuseLighting,
        result,
        "feDiffuseLighting",
        "result"
    );
    check_attr!(
        failures,
        SvgFeDistantLight,
        azimuth,
        "feDistantLight",
        "azimuth"
    );
    check_attr!(
        failures,
        SvgFeDistantLight,
        elevation,
        "feDistantLight",
        "elevation"
    );
    check_attr!(failures, SvgFePointLight, x, "fePointLight", "x");
    check_attr!(failures, SvgFePointLight, y, "fePointLight", "y");
    check_attr!(failures, SvgFePointLight, z, "fePointLight", "z");
    check_attr!(
        failures,
        SvgFeSpecularLighting,
        in_,
        "feSpecularLighting",
        "in"
    );
    check_attr!(
        failures,
        SvgFeSpecularLighting,
        surface_scale,
        "feSpecularLighting",
        "surfaceScale"
    );
    check_attr!(
        failures,
        SvgFeSpecularLighting,
        specular_constant,
        "feSpecularLighting",
        "specularConstant"
    );
    check_attr!(
        failures,
        SvgFeSpecularLighting,
        specular_exponent,
        "feSpecularLighting",
        "specularExponent"
    );
    check_attr!(
        failures,
        SvgFeSpecularLighting,
        kernel_unit_length,
        "feSpecularLighting",
        "kernelUnitLength"
    );
    check_attr!(
        failures,
        SvgFeSpecularLighting,
        result,
        "feSpecularLighting",
        "result"
    );
    check_attr!(failures, SvgFeSpotLight, x, "feSpotLight", "x");
    check_attr!(failures, SvgFeSpotLight, y, "feSpotLight", "y");
    check_attr!(failures, SvgFeSpotLight, z, "feSpotLight", "z");
    check_attr!(
        failures,
        SvgFeSpotLight,
        points_at_x,
        "feSpotLight",
        "pointsAtX"
    );
    check_attr!(
        failures,
        SvgFeSpotLight,
        points_at_y,
        "feSpotLight",
        "pointsAtY"
    );
    check_attr!(
        failures,
        SvgFeSpotLight,
        points_at_z,
        "feSpotLight",
        "pointsAtZ"
    );
    check_attr!(
        failures,
        SvgFeSpotLight,
        specular_exponent,
        "feSpotLight",
        "specularExponent"
    );
    check_attr!(
        failures,
        SvgFeSpotLight,
        limiting_cone_angle,
        "feSpotLight",
        "limitingConeAngle"
    );
    check_attr!(failures, SvgFeFuncA, table_values, "feFuncA", "tableValues");
    check_attr!(failures, SvgFeFuncA, slope, "feFuncA", "slope");
    check_attr!(failures, SvgFeFuncA, intercept, "feFuncA", "intercept");
    check_attr!(failures, SvgFeFuncA, amplitude, "feFuncA", "amplitude");
    check_attr!(failures, SvgFeFuncA, exponent, "feFuncA", "exponent");
    check_attr!(failures, SvgFeFuncA, offset, "feFuncA", "offset");
    check_attr!(failures, SvgFeFuncR, table_values, "feFuncR", "tableValues");
    check_attr!(failures, SvgFeFuncR, slope, "feFuncR", "slope");
    check_attr!(failures, SvgFeFuncR, intercept, "feFuncR", "intercept");
    check_attr!(failures, SvgFeFuncR, amplitude, "feFuncR", "amplitude");
    check_attr!(failures, SvgFeFuncR, exponent, "feFuncR", "exponent");
    check_attr!(failures, SvgFeFuncR, offset, "feFuncR", "offset");
    check_attr!(failures, SvgFeFuncG, table_values, "feFuncG", "tableValues");
    check_attr!(failures, SvgFeFuncG, slope, "feFuncG", "slope");
    check_attr!(failures, SvgFeFuncG, intercept, "feFuncG", "intercept");
    check_attr!(failures, SvgFeFuncG, amplitude, "feFuncG", "amplitude");
    check_attr!(failures, SvgFeFuncG, exponent, "feFuncG", "exponent");
    check_attr!(failures, SvgFeFuncG, offset, "feFuncG", "offset");
    check_attr!(failures, SvgFeFuncB, table_values, "feFuncB", "tableValues");
    check_attr!(failures, SvgFeFuncB, slope, "feFuncB", "slope");
    check_attr!(failures, SvgFeFuncB, intercept, "feFuncB", "intercept");
    check_attr!(failures, SvgFeFuncB, amplitude, "feFuncB", "amplitude");
    check_attr!(failures, SvgFeFuncB, exponent, "feFuncB", "exponent");
    check_attr!(failures, SvgFeFuncB, offset, "feFuncB", "offset");
    check_attr!(failures, SvgFont, horiz_adv_x, "font", "horiz-adv-x");
    check_attr!(failures, SvgFont, horiz_origin_x, "font", "horiz-origin-x");
    check_attr!(failures, SvgFont, horiz_origin_y, "font", "horiz-origin-y");
    check_attr!(failures, SvgFont, vert_adv_y, "font", "vert-adv-y");
    check_attr!(failures, SvgFont, vert_origin_x, "font", "vert-origin-x");
    check_attr!(failures, SvgFont, vert_origin_y, "font", "vert-origin-y");
    check_attr!(
        failures,
        SvgFontFace,
        font_family,
        "font-face",
        "font-family"
    );
    check_attr!(failures, SvgFontFace, font_size, "font-face", "font-size");
    check_attr!(failures, SvgFontFace, font_style, "font-face", "font-style");
    check_attr!(
        failures,
        SvgFontFace,
        font_weight,
        "font-face",
        "font-weight"
    );
    check_attr!(
        failures,
        SvgFontFace,
        units_per_em,
        "font-face",
        "units-per-em"
    );
    check_attr!(
        failures,
        SvgFontFace,
        underline_position,
        "font-face",
        "underline-position"
    );
    check_attr!(
        failures,
        SvgFontFace,
        underline_thickness,
        "font-face",
        "underline-thickness"
    );
    check_attr!(
        failures,
        SvgFontFace,
        overline_position,
        "font-face",
        "overline-position"
    );
    check_attr!(
        failures,
        SvgFontFace,
        overline_thickness,
        "font-face",
        "overline-thickness"
    );
    check_attr!(
        failures,
        SvgFontFace,
        strike_through_position,
        "font-face",
        "strike-through-position"
    );
    check_attr!(
        failures,
        SvgFontFace,
        strike_through_thickness,
        "font-face",
        "strike-through-thickness"
    );
    check_attr!(failures, SvgFontFace, ascent, "font-face", "ascent");
    check_attr!(failures, SvgFontFace, descent, "font-face", "descent");
    check_attr!(failures, SvgFontFaceUri, href, "font-face-uri", "href");
    check_attr!(failures, SvgFontFaceName, name, "font-face-name", "name");
    check_attr!(failures, SvgMissingGlyph, d, "missing-glyph", "d");
    check_attr!(
        failures,
        SvgMissingGlyph,
        horiz_adv_x,
        "missing-glyph",
        "horiz-adv-x"
    );
    check_attr!(
        failures,
        SvgMissingGlyph,
        vert_adv_y,
        "missing-glyph",
        "vert-adv-y"
    );
    check_attr!(failures, SvgGlyph, unicode, "glyph", "unicode");
    check_attr!(failures, SvgGlyph, glyph_name, "glyph", "glyph-name");
    check_attr!(failures, SvgGlyph, d, "glyph", "d");
    check_attr!(failures, SvgGlyph, horiz_adv_x, "glyph", "horiz-adv-x");
    check_attr!(failures, SvgGlyph, vert_adv_y, "glyph", "vert-adv-y");
    check_attr!(failures, SvgGlyph, arabic_form, "glyph", "arabic-form");
    check_attr!(failures, SvgGlyph, orientation, "glyph", "orientation");
    check_attr!(failures, SvgGlyph, lang, "glyph", "lang");
    check_attr!(failures, SvgHKern, k1, "hkern", "k1");
    check_attr!(failures, SvgHKern, k2, "hkern", "k2");
    check_attr!(failures, SvgHKern, k3, "hkern", "k3");
    check_attr!(failures, SvgHKern, k4, "hkern", "k4");
    check_attr!(failures, SvgHKern, u1, "hkern", "u1");
    check_attr!(failures, SvgHKern, u2, "hkern", "u2");
    check_attr!(failures, SvgHKern, g1, "hkern", "g1");
    check_attr!(failures, SvgHKern, g2, "hkern", "g2");
    check_attr!(failures, SvgVKern, k1, "vkern", "k1");
    check_attr!(failures, SvgVKern, k2, "vkern", "k2");
    check_attr!(failures, SvgVKern, k3, "vkern", "k3");
    check_attr!(failures, SvgVKern, k4, "vkern", "k4");
    check_attr!(failures, SvgVKern, u1, "vkern", "u1");
    check_attr!(failures, SvgVKern, u2, "vkern", "u2");
    check_attr!(failures, SvgVKern, g1, "vkern", "g1");
    check_attr!(failures, SvgVKern, g2, "vkern", "g2");
    check_attr!(failures, SvgLinearGradient, x1, "linearGradient", "x1");
    check_attr!(failures, SvgLinearGradient, y1, "linearGradient", "y1");
    check_attr!(failures, SvgLinearGradient, x2, "linearGradient", "x2");
    check_attr!(failures, SvgLinearGradient, y2, "linearGradient", "y2");
    check_attr!(
        failures,
        SvgLinearGradient,
        gradient_units,
        "linearGradient",
        "gradientUnits"
    );
    check_attr!(
        failures,
        SvgLinearGradient,
        spread_method,
        "linearGradient",
        "spreadMethod"
    );
    check_attr!(
        failures,
        SvgLinearGradient,
        gradient_transform,
        "linearGradient",
        "gradientTransform"
    );
    check_attr!(failures, SvgLinearGradient, href, "linearGradient", "href");
    check_attr!(failures, SvgRadialGradient, cx, "radialGradient", "cx");
    check_attr!(failures, SvgRadialGradient, cy, "radialGradient", "cy");
    check_attr!(failures, SvgRadialGradient, r, "radialGradient", "r");
    check_attr!(failures, SvgRadialGradient, fx, "radialGradient", "fx");
    check_attr!(failures, SvgRadialGradient, fy, "radialGradient", "fy");
    check_attr!(failures, SvgRadialGradient, fr, "radialGradient", "fr");
    check_attr!(
        failures,
        SvgRadialGradient,
        gradient_units,
        "radialGradient",
        "gradientUnits"
    );
    check_attr!(
        failures,
        SvgRadialGradient,
        spread_method,
        "radialGradient",
        "spreadMethod"
    );
    check_attr!(
        failures,
        SvgRadialGradient,
        gradient_transform,
        "radialGradient",
        "gradientTransform"
    );
    check_attr!(failures, SvgRadialGradient, href, "radialGradient", "href");
    check_attr!(failures, SvgStop, offset, "stop", "offset");
    check_attr!(failures, SvgStop, stop_color, "stop", "stop-color");
    check_attr!(failures, SvgStop, stop_opacity, "stop", "stop-opacity");
    check_attr!(failures, SvgMask, x, "mask", "x");
    check_attr!(failures, SvgMask, y, "mask", "y");
    check_attr!(failures, SvgMask, width, "mask", "width");
    check_attr!(failures, SvgMask, height, "mask", "height");
    check_attr!(failures, SvgMask, mask_units, "mask", "maskUnits");
    check_attr!(
        failures,
        SvgMask,
        mask_content_units,
        "mask",
        "maskContentUnits"
    );
    check_attr!(
        failures,
        SvgClipPath,
        clip_path_units,
        "clipPath",
        "clipPathUnits"
    );
    check_attr!(failures, SvgPattern, x, "pattern", "x");
    check_attr!(failures, SvgPattern, y, "pattern", "y");
    check_attr!(failures, SvgPattern, width, "pattern", "width");
    check_attr!(failures, SvgPattern, height, "pattern", "height");
    check_attr!(
        failures,
        SvgPattern,
        pattern_units,
        "pattern",
        "patternUnits"
    );
    check_attr!(
        failures,
        SvgPattern,
        pattern_content_units,
        "pattern",
        "patternContentUnits"
    );
    check_attr!(
        failures,
        SvgPattern,
        pattern_transform,
        "pattern",
        "patternTransform"
    );
    check_attr!(failures, SvgPattern, href, "pattern", "href");
    check_attr!(
        failures,
        SvgPattern,
        preserve_aspect_ratio,
        "pattern",
        "preserveAspectRatio"
    );
    check_attr!(failures, SvgPattern, view_box, "pattern", "viewBox");
    check_attr!(failures, SvgCircle, cx, "circle", "cx");
    check_attr!(failures, SvgCircle, cy, "circle", "cy");
    check_attr!(failures, SvgCircle, r, "circle", "r");
    check_attr!(failures, SvgCircle, path_length, "circle", "pathLength");
    check_attr!(failures, SvgEllipse, cx, "ellipse", "cx");
    check_attr!(failures, SvgEllipse, cy, "ellipse", "cy");
    check_attr!(failures, SvgEllipse, rx, "ellipse", "rx");
    check_attr!(failures, SvgEllipse, ry, "ellipse", "ry");
    check_attr!(failures, SvgEllipse, path_length, "ellipse", "pathLength");
    check_attr!(failures, SvgLine, x1, "line", "x1");
    check_attr!(failures, SvgLine, y1, "line", "y1");
    check_attr!(failures, SvgLine, x2, "line", "x2");
    check_attr!(failures, SvgLine, y2, "line", "y2");
    check_attr!(failures, SvgLine, path_length, "line", "pathLength");
    check_attr!(failures, SvgPolyline, points, "polyline", "points");
    check_attr!(failures, SvgPolyline, path_length, "polyline", "pathLength");
    check_attr!(failures, SvgPolygon, points, "polygon", "points");
    check_attr!(failures, SvgPolygon, path_length, "polygon", "pathLength");
    check_attr!(failures, SvgRect, x, "rect", "x");
    check_attr!(failures, SvgRect, y, "rect", "y");
    check_attr!(failures, SvgRect, width, "rect", "width");
    check_attr!(failures, SvgRect, height, "rect", "height");
    check_attr!(failures, SvgRect, rx, "rect", "rx");
    check_attr!(failures, SvgRect, ry, "rect", "ry");
    check_attr!(failures, SvgRect, path_length, "rect", "pathLength");
    check_attr!(failures, SvgPath, d, "path", "d");
    check_attr!(failures, SvgPath, path_length, "path", "pathLength");
    check_attr!(failures, SvgText, x, "text", "x");
    check_attr!(failures, SvgText, y, "text", "y");
    check_attr!(failures, SvgText, dx, "text", "dx");
    check_attr!(failures, SvgText, dy, "text", "dy");
    check_attr!(failures, SvgText, rotate, "text", "rotate");
    check_attr!(failures, SvgText, text_length, "text", "textLength");
    check_attr!(failures, SvgText, length_adjust, "text", "lengthAdjust");
    check_attr!(failures, SvgTspan, x, "tspan", "x");
    check_attr!(failures, SvgTspan, y, "tspan", "y");
    check_attr!(failures, SvgTspan, dx, "tspan", "dx");
    check_attr!(failures, SvgTspan, dy, "tspan", "dy");
    check_attr!(failures, SvgTspan, rotate, "tspan", "rotate");
    check_attr!(failures, SvgTspan, text_length, "tspan", "textLength");
    check_attr!(failures, SvgTspan, length_adjust, "tspan", "lengthAdjust");
    check_attr!(failures, SvgTextPath, href, "textPath", "href");
    check_attr!(
        failures,
        SvgTextPath,
        start_offset,
        "textPath",
        "startOffset"
    );
    check_attr!(failures, SvgTextPath, text_length, "textPath", "textLength");
    check_attr!(
        failures,
        SvgTextPath,
        length_adjust,
        "textPath",
        "lengthAdjust"
    );
    check_attr!(failures, SvgTextPath, side, "textPath", "side");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
