use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConnectedPlayerManager")]
cordl_type! {
    #[il2cpp("", "ConnectedPlayerManager", feature = "ConnectedPlayerManager")]
    class ConnectedPlayerManager: __il::Il2CppObject, contract = ConnectedPlayerManager_Methods {
        consts {
            invalidSortIndex: i32 = -1i32;
            kAllConnectionsId: u8 = 127u8;
            kLocalConnectionId: u8 = 0u8;
            kMaxUnreliableMessageLength: i32 = 412i32;
            kPingUpdateFrequencyMs: i64 = 2000i64;
            kTimeSensitiveAllowedReceiveWindowMs: i64 = 30i64;
        }
        types {
            #[cfg(feature = "ConnectedPlayerManager+InternalMessageType")]
            pub InternalMessageType = crate::GlobalNamespace::ConnectedPlayerManager_InternalMessageType;
            #[cfg(feature = "ConnectedPlayerManager+MessageType")]
            pub MessageType = crate::GlobalNamespace::ConnectedPlayerManager_MessageType;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ConnectedPlayerManager+InternalMessageType")]
cordl_type! {
    #[il2cpp("", "ConnectedPlayerManager/InternalMessageType")]
    enum ConnectedPlayerManager_InternalMessageType: u8 {
        GameSpecificMessageType = 12u8,
        KickPlayer = 8u8,
        MultiplayerSession = 7u8,
        Party = 6u8,
        Ping = 10u8,
        PlayerConnected = 1u8,
        PlayerDisconnected = 4u8,
        PlayerIdentity = 2u8,
        PlayerLatencyUpdate = 3u8,
        PlayerSortOrderUpdate = 5u8,
        PlayerStateUpdate = 9u8,
        Pong = 11u8,
        SyncTime = 0u8,
    }
}
#[cfg(feature = "cordl_class_ConnectedPlayerManager+MessageType")]
cordl_type! {
    #[il2cpp("", "ConnectedPlayerManager/MessageType")]
    enum ConnectedPlayerManager_MessageType: u8 {
        GameSpecificMessageType = 12u8,
        MultiplayerSession = 7u8,
        Party = 6u8,
        PlayerIdentity = 2u8,
    }
}
