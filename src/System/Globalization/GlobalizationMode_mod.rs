use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+GlobalizationMode")]
cordl_type! {
    #[il2cpp("System.Globalization", "GlobalizationMode", feature = "System+Globalization+GlobalizationMode")]
    class GlobalizationMode: __il::Il2CppObject {
        methods {
            static fn GetGlobalizationInvariantMode() -> bool;
            static fn get_Invariant() -> bool;
        }
    }
}
