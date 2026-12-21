use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+IPProtectionLevel")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "IPProtectionLevel")]
    enum IPProtectionLevel: i32 {
        EdgeRestricted = 20i32,
        Restricted = 30i32,
        Unrestricted = 10i32,
        Unspecified = -1i32,
    }
}
