use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConnectedPlayerExtension")]
cordl_type! {
    #[il2cpp("", "ConnectedPlayerExtension", feature = "ConnectedPlayerExtension")]
    class ConnectedPlayerExtension: __il::Il2CppObject {
        methods {
            inst fn ApplyIdentityData(identityData: crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData, player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            inst fn BuildIdentityData(avatars: crate::GlobalNamespace::MultiplayerAvatarsData, activeHand: crate::GlobalNamespace::MultiplayerActiveHand) -> crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
