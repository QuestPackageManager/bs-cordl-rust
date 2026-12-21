use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+AppInstallResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "AppInstallResult")]
    enum AppInstallResult: i32 {
        AuthorizationError = 6i32,
        DuplicateRequest = 3i32,
        InstallerError = 4i32,
        LowStorage = 1i32,
        NetworkError = 2i32,
        Success = 7i32,
        Unknown = 0i32,
        UserCancelled = 5i32,
    }
}
