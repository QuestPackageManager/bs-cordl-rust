use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConnectedPlayer_3")]
cordl_type! {
    #[il2cpp("", "ConnectedPlayer`3", feature = "ConnectedPlayer_3")]
    class ConnectedPlayer_3<TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>: __il::Il2CppObject, contract = ConnectedPlayer_3_Methods {
        implements {
            crate::GlobalNamespace::IConnectedPlayer,
        }
        fields {
            pub _userId: __il::Gc<__il::Il2CppString>,
            pub _userName: __il::Gc<__il::Il2CppString>,
            pub _isMe: bool,
            pub _isConnectionOwner: bool,
            pub _compatibilityVersion: __il::Gc<__il::Il2CppString>,
            pub _manager: __il::Gc<crate::GlobalNamespace::ConnectedPlayerManager_3<TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>>,
            pub _connection: __il::Gc<crate::GlobalNamespace::IConnection>,
            pub _parent: TConnectedPlayerImpl,
            pub _connectionId: u8,
            pub _remoteConnectionId: u8,
            pub _sortIndex: i32,
            pub _isConnected: bool,
            pub _disconnectedReason: crate::GlobalNamespace::DisconnectedReason,
            pub _isKicked: bool,
            pub _playerState: crate::GlobalNamespace::PlayerStateHash,
            pub _publicEncryptionKey: __il::Gc<__il::Il2CppArray<u8>>,
            pub _random: __il::Gc<__il::Il2CppArray<u8>>,
            pub _encryptionState: __il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>,
            pub _latency: __il::Gc<crate::GlobalNamespace::LongRollingAverage>,
        }
        consts {
            kFixedSyncTimeOffset: i64 = 33i64;
        }
        methods {
            inst fn Disconnect(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            abstract(17) fn GetGameSpecificPlayerIdentityData() -> TGameSpecificIdentityData;
            inst fn GetPlayerConnectedPacket() -> __il::Gc<crate::GlobalNamespace::PlayerConnectedPacket>;
            inst fn GetPlayerIdentityPacket() -> __il::Gc<crate::GlobalNamespace::PlayerIdentityPacket_1<TGameSpecificIdentityData>>;
            inst fn GetPlayerSortOrderPacket() -> __il::Gc<crate::GlobalNamespace::PlayerSortOrderPacket>;
            inst fn GetPlayerStatePacket() -> __il::Gc<crate::GlobalNamespace::PlayerStatePacket>;
            inst fn HasState(state: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(manager: __il::Gc<crate::GlobalNamespace::ConnectedPlayerManager_3<TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>>, connectionId: u8, remoteConnectionId: u8, connection: __il::Gc<crate::GlobalNamespace::IConnection>, parent: TConnectedPlayerImpl, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, isMe: bool, publicEncryptionKey: __il::Gc<__il::Il2CppArray<u8>>, random: __il::Gc<__il::Il2CppArray<u8>>, compatibilityVersion: __il::Gc<__il::Il2CppString>);
            inst fn SetEncryptionState(encryptionState: __il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>);
            inst fn SetKicked();
            inst fn SetPlayerState(playerState: crate::GlobalNamespace::PlayerStateHash);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn UpdateIdentity(packet: __il::Gc<crate::GlobalNamespace::PlayerIdentityPacket_1<TGameSpecificIdentityData>>);
            inst fn UpdateLatency(latency: i64);
            inst fn UpdateSortIndex(index: i32) -> bool;
            inst fn UpdateState(packet: __il::Gc<crate::GlobalNamespace::PlayerStatePacket>);
            inst fn _ctor(manager: __il::Gc<crate::GlobalNamespace::ConnectedPlayerManager_3<TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>>, connectionId: u8, remoteConnectionId: u8, connection: __il::Gc<crate::GlobalNamespace::IConnection>, parent: TConnectedPlayerImpl, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, isMe: bool, publicEncryptionKey: __il::Gc<__il::Il2CppArray<u8>>, random: __il::Gc<__il::Il2CppArray<u8>>, compatibilityVersion: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_compatibilityVersion() -> __il::Gc<__il::Il2CppString>;
            inst fn get_connection() -> __il::Gc<crate::GlobalNamespace::IConnection>;
            inst fn get_connectionId() -> u8;
            inst fn get_currentLatency() -> i64;
            inst fn get_disconnectedReason() -> crate::GlobalNamespace::DisconnectedReason;
            inst fn get_encryptionState() -> __il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>;
            inst fn get_hasValidLatency() -> bool;
            inst fn get_isConnected() -> bool;
            inst fn get_isConnectionOwner() -> bool;
            inst fn get_isDirectConnection() -> bool;
            inst fn get_isKicked() -> bool;
            inst fn get_isMe() -> bool;
            inst fn get_offsetSyncTime() -> i64;
            inst fn get_publicEncryptionKey() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_random() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_remoteConnectionId() -> u8;
            inst fn get_sortIndex() -> i32;
            inst fn get_userId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
