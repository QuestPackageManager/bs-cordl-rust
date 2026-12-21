use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+LaunchResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "LaunchResult")]
    enum LaunchResult: i32 {
        FailedGameAlreadyStarted = 3i32,
        FailedOtherReason = 6i32,
        FailedRoomFull = 2i32,
        FailedRoomNotFound = 4i32,
        FailedUserDeclined = 5i32,
        Success = 1i32,
        Unknown = 0i32,
    }
}
