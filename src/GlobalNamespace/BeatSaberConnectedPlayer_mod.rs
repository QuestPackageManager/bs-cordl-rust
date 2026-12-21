use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaberConnectedPlayer")]
cordl_type! {
    #[il2cpp("", "BeatSaberConnectedPlayer", feature = "BeatSaberConnectedPlayer")]
    class BeatSaberConnectedPlayer: crate::GlobalNamespace::ConnectedPlayer_3<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData> {
        implements {
            crate::GlobalNamespace::IBeatSaberConnectedPlayer,
            crate::GlobalNamespace::IConnectedPlayer,
        }
        fields {
            pub _playerAvatars: crate::GlobalNamespace::MultiplayerAvatarsData,
        }
        methods {
            virtual(17) fn GetGameSpecificPlayerIdentityData() -> crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData;
            inst fn GetPlayerAvatarPacket() -> __il::Gc<crate::GlobalNamespace::PlayerAvatarPacket>;
            ctor fn New(manager: __il::Gc<crate::GlobalNamespace::ConnectedPlayerManager_3<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData>>, connectionId: u8, remoteConnectionId: u8, connection: __il::Gc<crate::GlobalNamespace::IConnection>, parent: __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, isMe: bool, publicEncryptionKey: __il::Gc<__il::Il2CppArray<u8>>, random: __il::Gc<__il::Il2CppArray<u8>>, compatibilityVersion: __il::Gc<__il::Il2CppString>);
            inst fn SetMultiplayerAvatarsData(playerAvatars: crate::GlobalNamespace::MultiplayerAvatarsData);
            inst fn UpdateAvatar(packet: __il::Gc<crate::GlobalNamespace::PlayerAvatarPacket>);
            inst fn UpdateIdentity(identityData: crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData);
            inst fn _ctor(manager: __il::Gc<crate::GlobalNamespace::ConnectedPlayerManager_3<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData>>, connectionId: u8, remoteConnectionId: u8, connection: __il::Gc<crate::GlobalNamespace::IConnection>, parent: __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, isMe: bool, publicEncryptionKey: __il::Gc<__il::Il2CppArray<u8>>, random: __il::Gc<__il::Il2CppArray<u8>>, compatibilityVersion: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_multiplayerAvatarsData() -> crate::GlobalNamespace::MultiplayerAvatarsData;
        }
    }
}
