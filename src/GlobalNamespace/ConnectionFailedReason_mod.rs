use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConnectionFailedReason")]
cordl_type! {
    #[il2cpp("", "ConnectionFailedReason")]
    enum ConnectionFailedReason: i32 {
        AuthenticationFailed = 10i32,
        CertificateValidationFailed = 12i32,
        ConnectionCanceled = 2i32,
        FailedToFindMatch = 15i32,
        GameSessionEnded = 17i32,
        IncompatibleServerEnvironment = 16i32,
        InvalidPassword = 8i32,
        MultiplayerApiUnreachable = 9i32,
        NetworkNotConnected = 11i32,
        None = 0i32,
        ServerAlreadyExists = 4i32,
        ServerAtCapacity = 6i32,
        ServerDoesNotExist = 5i32,
        ServerEnvironmentNotDeployed = 18i32,
        ServerIsTerminating = 13i32,
        ServerUnreachable = 3i32,
        Timeout = 14i32,
        Unknown = 1i32,
        VersionMismatch = 7i32,
    }
}
