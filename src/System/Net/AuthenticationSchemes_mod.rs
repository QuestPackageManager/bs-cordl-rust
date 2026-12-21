use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+AuthenticationSchemes")]
cordl_type! {
    #[il2cpp("System.Net", "AuthenticationSchemes")]
    enum AuthenticationSchemes: i32 {
        Anonymous = 32768i32,
        Basic = 8i32,
        Digest = 1i32,
        IntegratedWindowsAuthentication = 6i32,
        Negotiate = 2i32,
        None = 0i32,
        Ntlm = 4i32,
    }
}
