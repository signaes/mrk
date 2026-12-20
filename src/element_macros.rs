//! Shared code-generation macros for typed HTML and SVG element wrappers.

/// Generates `pub struct $name(Element)` and a `Default` impl.
macro_rules! __define_struct {
    ($name:ident) => {
        /// Typed element wrapper.
        #[derive(Debug)]
        pub struct $name(crate::element::Element);

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }
    };
}
pub(crate) use __define_struct;

/// Generates the `new()` constructor.
macro_rules! __new_method {
    ($tag:literal) => {
        /// Create a new empty element with the matching tag.
        pub fn new() -> Self {
            Self(crate::element::el($tag))
        }
    };
}
pub(crate) use __new_method;

/// Generates `set_attrs()`, `append_attrs()`, `set_children()`, `render()`,
/// and the arbitrary-attribute setters.
macro_rules! __builder_methods {
    () => {
        /// Set the element's attributes, replacing any previously set.
        pub fn set_attrs(mut self, attrs: Vec<crate::attributes::Attribute>) -> Self {
            self.0 = self.0.set_attrs(attrs);
            self
        }
        /// Append attributes to the element.
        pub fn append_attrs(mut self, attrs: Vec<crate::attributes::Attribute>) -> Self {
            self.0 = self.0.append_attrs(attrs);
            self
        }
        /// Set the element's children, replacing any previously set.
        pub fn set_children(mut self, children: Vec<crate::node::Node>) -> Self {
            self.0 = self.0.set_children(children);
            self
        }
        /// Render to a string.
        pub fn render(&self) -> String {
            use crate::renderable::Renderable;
            self.0.render()
        }
        /// Add an arbitrary key-value attribute.
        pub fn attr(
            self,
            name: impl Into<crate::names::AttributeName>,
            value: impl Into<crate::names::AttributeValue>,
        ) -> Self {
            Self(self.0.push_attr(crate::attributes::attr(name).value(value)))
        }
        /// Add a boolean attribute (no value), e.g. `disabled`, `checked`,
        /// `readonly`. Renders as just the key (`<input disabled>`).
        pub fn bool_attr(self, name: impl Into<crate::names::AttributeName>) -> Self {
            Self(self.0.push_attr(crate::attributes::attr(name)))
        }
        /// Add a `data-*` attribute.
        pub fn data_attr(
            self,
            key: impl AsRef<str>,
            value: impl Into<crate::names::AttributeValue>,
        ) -> Self {
            let name = std::format!("data-{}", key.as_ref());
            Self(self.0.push_attr(crate::attributes::attr(name).value(value)))
        }
    };
}
pub(crate) use __builder_methods;

/// Generates one element-specific attribute setter.
macro_rules! __emitted_custom_method {
    ($method:ident, $attr:literal, $doc:expr) => {
        #[doc = $doc]
        pub fn $method(self, value: impl Into<crate::names::AttributeValue>) -> Self {
            Self(
                self.0
                    .push_attr(crate::attributes::attr($attr).value(value)),
            )
        }
    };
}
pub(crate) use __emitted_custom_method;

/// Generates one element-specific boolean attribute setter.
#[cfg(feature = "html")]
macro_rules! __emitted_bool_method {
    ($method:ident, $attr:literal, $doc:expr) => {
        #[doc = $doc]
        pub fn $method(self) -> Self {
            Self(self.0.push_attr(crate::attributes::attr($attr)))
        }
    };
}
#[cfg(feature = "html")]
pub(crate) use __emitted_bool_method;

/// Generates a list of attribute setters from `method(attr, doc)` pairs.
macro_rules! __attr_methods {
    ($($method:ident($attr:literal, $doc:expr)),+ $(,)?) => {
        $(
            $crate::element_macros::__emitted_custom_method!($method, $attr, $doc);
        )+
    };
}
pub(crate) use __attr_methods;

/// Adds no-argument boolean attribute setters to an existing typed element
/// wrapper. Use after `define_html_element!`.
#[cfg(feature = "html")]
macro_rules! add_bool_methods {
    ($name:ident, $($method:ident($attr:literal, $doc:expr)),+ $(,)?) => {
        impl $name {
            $(
                $crate::element_macros::__emitted_bool_method!($method, $attr, $doc);
            )+
        }
    };
}
#[cfg(feature = "html")]
pub(crate) use add_bool_methods;

/// Generates `From` and `Renderable` impls.
macro_rules! __from_impls {
    ($name:ident) => {
        impl From<$name> for crate::element::Element {
            fn from(e: $name) -> crate::element::Element {
                e.0
            }
        }
        impl From<$name> for crate::node::Node {
            fn from(e: $name) -> crate::node::Node {
                crate::node::Node::Element(e.0)
            }
        }
        impl crate::renderable::Renderable for $name {
            fn render(&self) -> String {
                self.0.render()
            }
        }
    };
}
pub(crate) use __from_impls;

/// Generates the common HTML/SVG global attribute setters.
macro_rules! __common_globals_methods {
    () => {
        $crate::element_macros::__attr_methods!(
            id("id", "Unique identifier for the element."),
            class("class", "Space-separated list of CSS class names."),
            style("style", "Inline CSS styles."),
            tabindex_global("tabindex", "Tab navigation order (global `tabindex`)."),
            lang_global("lang", "BCP 47 language tag (global `lang`)."),
            dir("dir", "Text directionality."),
            hidden("hidden", "Hidden state (HTML `hidden` attribute)."),
            draggable("draggable", "Draggable hint."),
            spellcheck_global("spellcheck", "Spellcheck hint (global `spellcheck`)."),
            title_global("title", "Advisory title (global `title`)."),
            translate("translate", "Translation hint."),
            contenteditable("contenteditable", "Contenteditable mode."),
            nonce_global("nonce", "CSP nonce (global `nonce`)."),
            slot("slot", "Shadow DOM slot name."),
            part("part", "Shadow DOM `::part()` name."),
            inputmode("inputmode", "Virtual keyboard hint."),
            enterkeyhint("enterkeyhint", "Enter key label hint."),
            popover("popover", "Popover API marker."),
            custom_element("is", "Customized built-in element name (global `is`)."),
            autofocus_global(
                "autofocus",
                "Boolean focus-on-load flag (global `autofocus`)."
            ),
            form_global("form", "Form association (global `form`)."),
            list_global("list", "Datalist reference (global `list`)."),
            autocomplete_global("autocomplete", "Autofill hint (global `autocomplete`)."),
        );
    };
}
pub(crate) use __common_globals_methods;

/// Generates the event-handler attribute setters.
macro_rules! __event_handlers_methods {
    () => {
        $crate::element_macros::__attr_methods!(
            onclick("onclick", "Click handler."),
            onchange("onchange", "Change handler."),
            oninput("oninput", "Input handler."),
            onsubmit("onsubmit", "Submit handler."),
            onfocus("onfocus", "Focus handler."),
            onblur("onblur", "Blur handler."),
            onkeydown("onkeydown", "Keydown handler."),
            onkeyup("onkeyup", "Keyup handler."),
            onmousedown("onmousedown", "Mousedown handler."),
            onmouseup("onmouseup", "Mouseup handler."),
            onmouseover("onmouseover", "Mouseover handler."),
            onmouseout("onmouseout", "Mouseout handler."),
            onmousemove("onmousemove", "Mousemove handler."),
            onload("onload", "Load handler."),
        );
    };
}
pub(crate) use __event_handlers_methods;

/// Generates the full ARIA attribute setter set.
macro_rules! __aria_all_methods {
    () => {
        $crate::element_macros::__attr_methods!(
            aria_label("aria-label", "Set `aria-label`."),
            aria_labelledby("aria-labelledby", "Set `aria-labelledby`."),
            aria_describedby("aria-describedby", "Set `aria-describedby`."),
            aria_description("aria-description", "Set `aria-description`."),
            aria_hidden("aria-hidden", "Set `aria-hidden`."),
            aria_role("role", "Set the `role` attribute."),
            aria_live("aria-live", "Set `aria-live`."),
            aria_current("aria-current", "Set `aria-current`."),
            aria_required("aria-required", "Set `aria-required`."),
            aria_disabled("aria-disabled", "Set `aria-disabled`."),
            aria_expanded("aria-expanded", "Set `aria-expanded`."),
            aria_selected("aria-selected", "Set `aria-selected`."),
            aria_checked("aria-checked", "Set `aria-checked`."),
            aria_pressed("aria-pressed", "Set `aria-pressed`."),
            aria_haspopup("aria-haspopup", "Set `aria-haspopup`."),
            aria_invalid("aria-invalid", "Set `aria-invalid`."),
            aria_readonly("aria-readonly", "Set `aria-readonly`."),
            aria_busy("aria-busy", "Set `aria-busy`."),
            aria_relevant("aria-relevant", "Set `aria-relevant`."),
            aria_atomic("aria-atomic", "Set `aria-atomic`."),
            aria_details("aria-details", "Set `aria-details`."),
            aria_errormessage("aria-errormessage", "Set `aria-errormessage`."),
            aria_controls("aria-controls", "Set `aria-controls`."),
            aria_flowto("aria-flowto", "Set `aria-flowto`."),
            aria_owns("aria-owns", "Set `aria-owns`."),
            aria_activedescendant("aria-activedescendant", "Set `aria-activedescendant`."),
            aria_keyshortcuts("aria-keyshortcuts", "Set `aria-keyshortcuts`."),
            aria_posinset("aria-posinset", "Set `aria-posinset`."),
            aria_setsize("aria-setsize", "Set `aria-setsize`."),
            aria_level("aria-level", "Set `aria-level`."),
            aria_orientation("aria-orientation", "Set `aria-orientation`."),
            aria_valuemax("aria-valuemax", "Set `aria-valuemax`."),
            aria_valuemin("aria-valuemin", "Set `aria-valuemin`."),
            aria_valuenow("aria-valuenow", "Set `aria-valuenow`."),
            aria_valuetext("aria-valuetext", "Set `aria-valuetext`."),
            aria_colcount("aria-colcount", "Set `aria-colcount`."),
            aria_rowcount("aria-rowcount", "Set `aria-rowcount`."),
            aria_colindex("aria-colindex", "Set `aria-colindex`."),
            aria_rowindex("aria-rowindex", "Set `aria-rowindex`."),
            aria_colspan("aria-colspan", "Set `aria-colspan`."),
            aria_rowspan("aria-rowspan", "Set `aria-rowspan`."),
            aria_colheader("aria-colheader", "Set `aria-colheader`."),
            aria_rowheader("aria-rowheader", "Set `aria-rowheader`."),
            aria_modal("aria-modal", "Set `aria-modal`."),
            aria_multiline("aria-multiline", "Set `aria-multiline`."),
            aria_multiselectable("aria-multiselectable", "Set `aria-multiselectable`."),
            aria_dropeffect("aria-dropeffect", "Set `aria-dropeffect`."),
            aria_roledescription("aria-roledescription", "Set `aria-roledescription`."),
        );
    };
}
pub(crate) use __aria_all_methods;

/// Generates only the `aria-hidden` setter.
#[cfg(feature = "html")]
macro_rules! __aria_hidden_methods {
    () => {
        $crate::element_macros::__emitted_custom_method!(
            aria_hidden,
            "aria-hidden",
            "Set `aria-hidden`."
        );
    };
}
#[cfg(feature = "html")]
pub(crate) use __aria_hidden_methods;

/// Generates a free factory function for a typed element wrapper.
macro_rules! factory {
    ($(#[$meta:meta])* $fn_name:ident, $type:ident) => {
        $(#[$meta])*
        pub fn $fn_name() -> $type {
            $type::new()
        }
    };
}
pub(crate) use factory;
