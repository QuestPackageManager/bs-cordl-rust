use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+RuntimeFeature")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "RuntimeFeature", feature = "System+Runtime+CompilerServices+RuntimeFeature")]
    class RuntimeFeature: __il::Il2CppObject {
        methods {
            static fn get_IsDynamicCodeSupported() -> bool;
        }
    }
}
