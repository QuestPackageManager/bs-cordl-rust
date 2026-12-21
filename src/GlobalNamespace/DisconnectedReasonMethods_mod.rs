use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DisconnectedReasonMethods")]
cordl_type! {
    #[il2cpp("", "DisconnectedReasonMethods", feature = "DisconnectedReasonMethods")]
    class DisconnectedReasonMethods: __il::Il2CppObject {
        consts {
            kDisconnectedKicked: &'static str = "DISCONNECTED_KICKED";
            kDisconnectedMasterServerUnreachable: &'static str = "DISCONNECTED_MASTER_SERVER_UNREACHABLE";
            kDisconnectedServerAtCapacity: &'static str = "DISCONNECTED_SERVER_AT_CAPACITY";
            kDisconnectedServerConnectionClosed: &'static str = "DISCONNECTED_SERVER_SHUT_DOWN";
            kDisconnectedServerTerminated: &'static str = "DISCONNECTED_SERVER_SHUT_DOWN";
            kDisconnectedTimeout: &'static str = "DISCONNECTED_TIMEOUT";
            kDisconnectedUnknown: &'static str = "DISCONNECTED_UNKNOWN";
            kDisconnectedUserInitiated: &'static str = "DISCONNECTED_USER_INITIATED";
        }
        methods {
            static fn ErrorCode(disconnectedReason: crate::GlobalNamespace::DisconnectedReason) -> __il::Gc<__il::Il2CppString>;
            static fn LocalizedKey(connectionFailedReason: crate::GlobalNamespace::DisconnectedReason) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
