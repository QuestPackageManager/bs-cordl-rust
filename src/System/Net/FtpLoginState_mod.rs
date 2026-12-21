use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+FtpLoginState")]
cordl_type! {
    #[il2cpp("System.Net", "FtpLoginState")]
    enum FtpLoginState: u8 {
        LoggedIn = 1u8,
        LoggedInButNeedsRelogin = 2u8,
        NotLoggedIn = 0u8,
        ReloginFailed = 3u8,
    }
}
