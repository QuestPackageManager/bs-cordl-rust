use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConnectionFailedReasonMethods")]
cordl_type! {
    #[il2cpp("", "ConnectionFailedReasonMethods", feature = "ConnectionFailedReasonMethods")]
    class ConnectionFailedReasonMethods: __il::Il2CppObject {
        consts {
            kConnectionFailedConnectionCanceled: &'static str = "SERVER_CONNECTION_FAILED_TRY_AGAIN";
            kConnectionFailedFailedToFindMatch: &'static str = "CONNECTION_FAILED_FAILED_TO_FIND_MATCH";
            kConnectionFailedIncompatibleServerEnvironment: &'static str = "CONNECTION_FAILED_INCOMPATIBLE_SERVER_ENVIRONMENT";
            kConnectionFailedInvalidPassword: &'static str = "CONNECTION_FAILED_INVALID_PASSWORD";
            kConnectionFailedMasterServerCertificateValidationFailed: &'static str = "CONNECTION_FAILED_NETWORK_NOT_CONNECTED";
            kConnectionFailedMasterServerNotAuthenticated: &'static str = "SERVER_CONNECTION_FAILED_TRY_AGAIN";
            kConnectionFailedMasterServerUnreachable: &'static str = "SERVER_CONNECTION_FAILED_TRY_AGAIN";
            kConnectionFailedNetworkNotConnected: &'static str = "CONNECTION_FAILED_NETWORK_NOT_CONNECTED";
            kConnectionFailedServerAtCapacity: &'static str = "CONNECTION_FAILED_SERVER_AT_CAPACITY";
            kConnectionFailedServerDoesNotExist: &'static str = "CONNECTION_FAILED_SERVER_DOES_NOT_EXIST";
            kConnectionFailedServerIsTerminating: &'static str = "CONNECTION_FAILED_SERVER_DOES_NOT_EXIST";
            kConnectionFailedServerUnreachable: &'static str = "SERVER_CONNECTION_FAILED_TRY_AGAIN";
            kConnectionFailedTimeout: &'static str = "CONNECTION_FAILED_TIMEOUT";
            kConnectionFailedUnknown: &'static str = "SERVER_CONNECTION_FAILED_TRY_AGAIN";
            kConnectionFailedVersionMismatch: &'static str = "CONNECTION_FAILED_VERSION_MISMATCH";
        }
        methods {
            static fn ErrorCode(connectionFailedReason: crate::GlobalNamespace::ConnectionFailedReason) -> __il::Gc<__il::Il2CppString>;
            static fn LocalizedKey(connectionFailedReason: crate::GlobalNamespace::ConnectionFailedReason) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
