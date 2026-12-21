use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngineInternal+DisplayInternal")]
cordl_type! {
    #[il2cpp("UnityEngineInternal", "DisplayInternal", feature = "UnityEngineInternal+DisplayInternal")]
    class DisplayInternal: __il::Il2CppObject {
        methods {
            static fn IsASecondaryDisplayIndex(displayIndex: i32) -> bool;
            static fn PrimaryDisplayIndex() -> i32;
        }
    }
}
