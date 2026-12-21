use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+PlatformInitializeResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "PlatformInitializeResult")]
    enum PlatformInitializeResult: i32 {
        FileInvalid = -3i32,
        InvalidCredentials = -8i32,
        NotEntitled = -9i32,
        PreLoaded = -2i32,
        SignatureInvalid = -4i32,
        Success = 0i32,
        UnableToVerify = -5i32,
        Uninitialized = -1i32,
        Unknown = -7i32,
        VersionMismatch = -6i32,
    }
}
