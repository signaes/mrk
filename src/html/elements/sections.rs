//! Section-level elements (`<body>`, `<article>`, `<nav>`, headings, etc.).

use super::macros::{define_html_element, factory};

define_html_element!(HtmlBody, "body", all);
define_html_element!(HtmlArticle, "article", all);
define_html_element!(HtmlSection, "section", all);
define_html_element!(HtmlNav, "nav", all);
define_html_element!(HtmlAside, "aside", all);
define_html_element!(HtmlH1, "h1", all);
define_html_element!(HtmlH2, "h2", all);
define_html_element!(HtmlH3, "h3", all);
define_html_element!(HtmlH4, "h4", all);
define_html_element!(HtmlH5, "h5", all);
define_html_element!(HtmlH6, "h6", all);
define_html_element!(HtmlHeader, "header", all);
define_html_element!(HtmlFooter, "footer", all);
define_html_element!(HtmlAddress, "address", all);
define_html_element!(HtmlMain, "main", all);
define_html_element!(HtmlSearch, "search", all);
define_html_element!(HtmlHgroup, "hgroup", all);

factory!(
    /// Create a new [`HtmlBody`] element (`<body>`).
    body,
    HtmlBody
);
factory!(
    /// Create a new [`HtmlArticle`] element (`<article>`).
    article,
    HtmlArticle
);
factory!(
    /// Create a new [`HtmlSection`] element (`<section>`).
    section,
    HtmlSection
);
factory!(
    /// Create a new [`HtmlNav`] element (`<nav>`).
    nav,
    HtmlNav
);
factory!(
    /// Create a new [`HtmlAside`] element (`<aside>`).
    aside,
    HtmlAside
);
factory!(
    /// Create a new [`HtmlH1`] element (`<h1>`).
    h1,
    HtmlH1
);
factory!(
    /// Create a new [`HtmlH2`] element (`<h2>`).
    h2,
    HtmlH2
);
factory!(
    /// Create a new [`HtmlH3`] element (`<h3>`).
    h3,
    HtmlH3
);
factory!(
    /// Create a new [`HtmlH4`] element (`<h4>`).
    h4,
    HtmlH4
);
factory!(
    /// Create a new [`HtmlH5`] element (`<h5>`).
    h5,
    HtmlH5
);
factory!(
    /// Create a new [`HtmlH6`] element (`<h6>`).
    h6,
    HtmlH6
);
factory!(
    /// Create a new [`HtmlHeader`] element (`<header>`).
    header,
    HtmlHeader
);
factory!(
    /// Create a new [`HtmlFooter`] element (`<footer>`).
    footer,
    HtmlFooter
);
factory!(
    /// Create a new [`HtmlAddress`] element (`<address>`).
    address,
    HtmlAddress
);
factory!(
    /// Create a new [`HtmlMain`] element (`<main>`).
    main,
    HtmlMain
);
factory!(
    /// Create a new [`HtmlSearch`] element (`<search>`).
    search,
    HtmlSearch
);
factory!(
    /// Create a new [`HtmlHgroup`] element (`<hgroup>`).
    hgroup,
    HtmlHgroup
);

#[cfg(test)]
mod tests;
