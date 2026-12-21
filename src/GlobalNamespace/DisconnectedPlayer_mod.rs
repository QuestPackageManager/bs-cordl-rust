use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DisconnectedPlayer")]
cordl_type! {
    #[il2cpp("", "DisconnectedPlayer", feature = "DisconnectedPlayer")]
    class DisconnectedPlayer: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IConnectedPlayer,
        }
        fields {
            pub _userId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _userName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _sortIndex_k__BackingField: i32,
        }
        methods {
            inst fn HasState(state: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, sortIndex: i32);
            inst fn _ctor(userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, sortIndex: i32) = ".ctor";
            inst fn get_compatibilityVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_currentLatency() -> i64;
            inst fn get_disconnectedReason() -> crate::GlobalNamespace::DisconnectedReason;
            inst fn get_hasValidLatency() -> bool;
            inst fn get_isConnected() -> bool;
            inst fn get_isConnectionOwner() -> bool;
            inst fn get_isFailed() -> bool;
            inst fn get_isKicked() -> bool;
            inst fn get_isMe() -> bool;
            inst fn get_offsetSyncTime() -> i64;
            inst fn get_sortIndex() -> i32;
            inst fn get_userId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_userId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_userName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
