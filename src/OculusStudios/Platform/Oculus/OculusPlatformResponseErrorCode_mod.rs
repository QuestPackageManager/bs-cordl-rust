use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Oculus+OculusPlatformResponseErrorCode")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Oculus", "OculusPlatformResponseErrorCode")]
    enum OculusPlatformResponseErrorCode: i32 {
        AUTHENTICATION_ERROR = 2i32,
        CALLER_NOT_SIGNED = 5i32,
        NETWORK_ERROR = 3i32,
        PERMISSIONS_FAILURE = 7i32,
        STORE_INSTALLATION_ERROR = 4i32,
        UNKNOWN_ERROR = 1i32,
        UNKNOWN_SERVER_ERROR = 6i32,
    }
}
