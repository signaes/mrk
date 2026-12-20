use super::*;
use std::borrow::Cow;

macro_rules! name_type_tests {
    ($name:ident, $test_name:ident) => {
        #[test]
        fn $test_name() {
            let literal = $name::new("value");
            assert_eq!(literal.as_str(), "value");
            assert_eq!(AsRef::<str>::as_ref(&literal), "value");
            assert_eq!(literal.to_string(), "value");
            assert_eq!(literal, "value");
            assert!(PartialEq::<str>::eq(&literal, "value"));

            let borrowed = $name::from("literal");
            assert_eq!(borrowed, "literal");

            let owned = $name::from(String::from("owned"));
            assert_eq!(owned, "owned");

            let cow_borrowed = $name::from(Cow::Borrowed("cow-borrowed"));
            assert_eq!(cow_borrowed, "cow-borrowed");

            let cow_owned = $name::from(Cow::Owned(String::from("cow-owned")));
            assert_eq!(cow_owned, "cow-owned");

            let dynamic = String::from("dynamic");
            assert_eq!($name::new(dynamic), "dynamic");
        }
    };
}

name_type_tests!(TagName, tag_name_behaviour);
name_type_tests!(AttributeName, attribute_name_behaviour);
name_type_tests!(AttributeValue, attribute_value_behaviour);
