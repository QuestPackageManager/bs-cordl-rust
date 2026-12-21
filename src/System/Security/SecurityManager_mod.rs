use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+SecurityManager")]
cordl_type! {
    #[il2cpp("System.Security", "SecurityManager", feature = "System+Security+SecurityManager")]
    class SecurityManager: __il::Il2CppObject {
        methods {
            static fn EnsureElevatedPermissions();
            static fn get_SecurityEnabled() -> bool;
        }
    }
}
