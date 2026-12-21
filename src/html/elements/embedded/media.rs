//! embedded media elements.

use super::super::macros::{add_bool_methods, define_html_element, factory};

define_html_element!(
    HtmlVideo,
    "video",
    all,
    src(
        "src",
        r#"URL of the video to play.

An alternative to nesting `<source>` elements, which is preferred for serving multiple formats or fallbacks."#
    ),
    poster(
        "poster",
        r#"URL of an image to display before the video starts playing.

A typical use is a thumbnail or "play" overlay."#
    ),
    preload(
        "preload",
        r#"Hint for how aggressively the user agent should preload the media.

One of:
- `none` (do not preload; the user is not expected to need it)
- `metadata` (preload only metadata, e.g. duration and dimensions)
- `auto` (the user agent may preload the whole media)

The attribute is ignored when `autoplay` is present."#
    ),
    width(
        "width",
        r#"Display width in CSS pixels (a valid non-negative integer)."#
    ),
    height(
        "height",
        r#"Display height in CSS pixels (a valid non-negative integer)."#
    ),
    crossorigin(
        "crossorigin",
        r#"CORS setting for the video request.

One of:
- `anonymous`
- `use-credentials`

Required to use the video with `<canvas>` in a non-CORS-disabled way."#
    )
);

add_bool_methods!(
    HtmlVideo,
    controls(
        "controls",
        r#"Boolean attribute. When present, the user agent displays its default media controls (play, pause, volume, fullscreen, etc.).

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    ),
    autoplay(
        "autoplay",
        r#"Boolean attribute. When present, the media begins playback as soon as it can do so without stopping.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. Many browsers restrict autoplay to muted media or require user activation."#
    ),
    loop_attr(
        "loop",
        r#"Boolean attribute. When present, the media automatically seeks back to the start after reaching the end.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    ),
    muted(
        "muted",
        r#"Boolean attribute. When present, the audio output is silenced by default.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. Required for autoplay in many browsers."#
    ),
    playsinline(
        "playsinline",
        r#"Boolean attribute. When present, hints that the video should play inline (within the page) rather than entering the platform's native fullscreen player on iOS.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    )
);

define_html_element!(
    HtmlAudio,
    "audio",
    all,
    src(
        "src",
        r#"URL of the audio to play.

An alternative to nesting `<source>` elements."#
    ),
    preload(
        "preload",
        r#"Hint for how aggressively the user agent should preload the media.

One of:
- `none` (do not preload)
- `metadata` (preload only metadata)
- `auto` (the user agent may preload the whole media)

Ignored when `autoplay` is present."#
    ),
    crossorigin(
        "crossorigin",
        r#"CORS setting for the audio request.

One of:
- `anonymous`
- `use-credentials`"#
    )
);

add_bool_methods!(
    HtmlAudio,
    controls(
        "controls",
        r#"Boolean attribute. When present, the user agent displays its default media controls.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    ),
    autoplay(
        "autoplay",
        r#"Boolean attribute. When present, audio playback begins as soon as it can without stopping.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. Many browsers restrict autoplay to muted media or require user activation."#
    ),
    loop_attr(
        "loop",
        r#"Boolean attribute. When present, audio automatically seeks back to the start after reaching the end.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`."#
    ),
    muted(
        "muted",
        r#"Boolean attribute. When present, the audio output is silenced by default.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. Required for autoplay in many browsers."#
    )
);

define_html_element!(
    HtmlTrack,
    "track",
    aria_hidden_only,
    src(
        "src",
        r#"URL of the track file (e.g. a WebVTT `.vtt` file for subtitles or captions)."#
    ),
    kind(
        "kind",
        r#"Type of text track.

One of:
- `subtitles` (translation; default)
- `captions` (transcription of dialog and important sounds)
- `descriptions` (audio description of visual content)
- `chapters` (chapter titles, navigable)
- `metadata` (script-only data, not shown to the user)"#
    ),
    srclang(
        "srclang",
        r#"Language of the track text as a BCP 47 language tag (e.g. `en`, `fr`).

Required when `kind` is `subtitles`."#
    ),
    label(
        "label",
        r#"User-visible title for the track; shown in the user agent's caption picker."#
    )
);

add_bool_methods!(
    HtmlTrack,
    default_attr(
        "default",
        r#"Boolean attribute. When present, the track is enabled by default if the user has not chosen another.

This is a boolean attribute. In HTML, presence is sufficient; the value is conventionally an empty string or `"true"`. Only one `<track>` per media element may have this attribute."#
    )
);

factory!(
    /// Create a new [`HtmlVideo`] element (`<video>`).
    video,
    HtmlVideo
);

factory!(
    /// Create a new [`HtmlAudio`] element (`<audio>`).
    audio,
    HtmlAudio
);

factory!(
    /// Create a new [`HtmlTrack`] element (`<track>`).
    track,
    HtmlTrack
);
