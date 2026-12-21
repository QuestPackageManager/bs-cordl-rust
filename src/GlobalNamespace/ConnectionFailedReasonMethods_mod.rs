use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConnectionFailedReasonMethods")]
cordl_type! {
    #[il2cpp("", "ConnectionFailedReasonMethods", feature = "ConnectionFailedReasonMethods")]
    class ConnectionFailedReasonMethods: __il::Il2CppObject {
        consts {
            kConnectionFailedFailedToFindMatch: &'static str = "CONNECTION_FAILED_FAILED_TO_FIND_MATCH";
            kConnectionFailedGameSessionEnded: &'static str = "CONNECTION_FAILED_GAME_SESSION_ENDED";
            kConnectionFailedIncompatibleServerEnvironment: &'static str = "CONNECTION_FAILED_INCOMPATIBLE_SERVER_ENVIRONMENT";
            kConnectionFailedInvalidPassword: &'static str = "CONNECTION_FAILED_INVALID_PASSWORD";
            kConnectionFailedServerAtCapacity: &'static str = "CONNECTION_FAILED_SERVER_AT_CAPACITY";
            kConnectionFailedTimeout: &'static str = "CONNECTION_FAILED_TIMEOUT";
            kConnectionFailedVersionMismatch: &'static str = "CONNECTION_FAILED_VERSION_MISMATCH";
        }
        methods {
            static fn ErrorCode(connectionFailedReason: crate::GlobalNamespace::ConnectionFailedReason) -> __il::Gc<__il::Il2CppString>;
            static fn LocalizedKey(connectionFailedReason: crate::GlobalNamespace::ConnectionFailedReason) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
