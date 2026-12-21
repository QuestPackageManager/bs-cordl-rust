use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+AccessControlType")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "AccessControlType")]
    enum AccessControlType: i32 {
        Allow = 0i32,
        Deny = 1i32,
    }
}
