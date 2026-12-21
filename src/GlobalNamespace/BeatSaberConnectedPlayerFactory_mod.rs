use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaberConnectedPlayerFactory")]
cordl_type! {
    #[il2cpp("", "BeatSaberConnectedPlayerFactory", feature = "BeatSaberConnectedPlayerFactory")]
    class BeatSaberConnectedPlayerFactory: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IConnectedPlayerFactory_3<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData>,
        }
        methods {
            inst fn CreateDirectlyConnectedPlayer(manager: __il::Gc<crate::GlobalNamespace::ConnectedPlayerManager_3<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData>>, connectionId: u8, connection: __il::Gc<crate::GlobalNamespace::IConnection>) -> __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>;
            inst fn CreateLocalPlayer(manager: __il::Gc<crate::GlobalNamespace::ConnectedPlayerManager_3<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData>>, userId: __il::Gc<__il::Il2CppString>, userName: __il::Gc<__il::Il2CppString>, isConnectionOwner: bool, publicEncryptionKey: __il::Gc<__il::Il2CppArray<u8>>, random: __il::Gc<__il::Il2CppArray<u8>>, compatibilityVersion: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>;
            inst fn CreateRemoteConnectedPlayer(manager: __il::Gc<crate::GlobalNamespace::ConnectedPlayerManager_3<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData>>, connectionId: u8, packet: __il::Gc<crate::GlobalNamespace::PlayerConnectedPacket>, parent: __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>) -> __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
