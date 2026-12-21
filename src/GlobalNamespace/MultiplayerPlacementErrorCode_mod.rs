use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerPlacementErrorCode")]
cordl_type! {
    #[il2cpp("", "MultiplayerPlacementErrorCode")]
    enum MultiplayerPlacementErrorCode: i32 {
        AuthenticationFailed = 5i32,
        ConnectionCanceled = 2i32,
        GameSessionEnded = 9i32,
        MatchmakingTimeout = 7i32,
        MismatchedServerEnvironment = 8i32,
        RequestTimeout = 6i32,
        ServerAtCapacity = 4i32,
        ServerDoesNotExist = 3i32,
        ServerEnvironmentNotDeployed = 10i32,
        Success = 0i32,
        Unknown = 1i32,
    }
}
