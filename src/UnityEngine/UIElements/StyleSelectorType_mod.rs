use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleSelectorType")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleSelectorType")]
    enum StyleSelectorType: i32 {
        Unknown = 0i32,
        Wildcard = 1i32,
        Type = 2i32,
        Class = 3i32,
        PseudoClass = 4i32,
        RecursivePseudoClass = 5i32,
        _cordl_ID = 6i32 => "ID",
        Predicate = 7i32,
    }
}
