use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+EventSystemHelpers")]
cordl_type! {
    #[il2cpp("HMUI", "EventSystemHelpers", feature = "HMUI+EventSystemHelpers")]
    class EventSystemHelpers: __il::Il2CppObject {
        methods {
            static fn IsInputFieldSelected() -> bool;
        }
    }
}
