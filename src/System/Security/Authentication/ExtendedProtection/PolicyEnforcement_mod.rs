use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Authentication+ExtendedProtection+PolicyEnforcement")]
cordl_type! {
    #[il2cpp("System.Security.Authentication.ExtendedProtection", "PolicyEnforcement")]
    enum PolicyEnforcement: i32 {
        Always = 2i32,
        Never = 0i32,
        WhenSupported = 1i32,
    }
}
