use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IConnectedPlayer")]
cordl_type! {
    #[il2cpp("", "IConnectedPlayer", feature = "IConnectedPlayer")]
    interface IConnectedPlayer, contract = IConnectedPlayer_Methods {
        methods {
            virtual(12) fn HasState(state: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(11) fn get_compatibilityVersion() -> __il::Gc<__il::Il2CppString>;
            virtual(4) fn get_currentLatency() -> i64;
            virtual(6) fn get_disconnectedReason() -> crate::GlobalNamespace::DisconnectedReason;
            virtual(3) fn get_hasValidLatency() -> bool;
            virtual(5) fn get_isConnected() -> bool;
            virtual(7) fn get_isConnectionOwner() -> bool;
            virtual(10) fn get_isKicked() -> bool;
            virtual(0) fn get_isMe() -> bool;
            virtual(8) fn get_offsetSyncTime() -> i64;
            virtual(9) fn get_sortIndex() -> i32;
            virtual(1) fn get_userId() -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn get_userName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
