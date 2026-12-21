use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+AttributeMatchState")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "AttributeMatchState")]
    enum AttributeMatchState: i32 {
        AnyAttributeLax = 4i32,
        AnyAttributeSkip = 5i32,
        AnyIdAttributeFound = 1i32,
        AttributeFound = 0i32,
        AttributeNameMismatch = 8i32,
        ProhibitedAnyAttribute = 6i32,
        ProhibitedAttribute = 7i32,
        UndeclaredAttribute = 3i32,
        UndeclaredElementAndAttribute = 2i32,
        ValidateAttributeInvalidCall = 9i32,
    }
}
