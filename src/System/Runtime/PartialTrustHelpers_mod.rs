use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+PartialTrustHelpers")]
cordl_type! {
    #[il2cpp("System.Runtime", "PartialTrustHelpers", feature = "System+Runtime+PartialTrustHelpers")]
    class PartialTrustHelpers: __il::Il2CppObject {
        methods {
            static fn HasEtwPermissions() -> bool;
        }
    }
}
