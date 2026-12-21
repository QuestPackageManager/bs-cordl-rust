use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+EnvironmentHelpers")]
cordl_type! {
    #[il2cpp("System", "EnvironmentHelpers", feature = "System+EnvironmentHelpers")]
    class EnvironmentHelpers: __il::Il2CppObject {
        methods {
            static fn IsWindowsVistaOrAbove() -> bool;
        }
    }
}
