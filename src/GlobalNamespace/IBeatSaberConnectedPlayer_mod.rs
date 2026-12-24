use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBeatSaberConnectedPlayer")]
cordl_type! {
    #[il2cpp("", "IBeatSaberConnectedPlayer", feature = "IBeatSaberConnectedPlayer")]
    interface IBeatSaberConnectedPlayer, contract = IBeatSaberConnectedPlayer_Methods {
        implements {
            crate::GlobalNamespace::IConnectedPlayer,
        }
        methods {
            virtual(6) fn SetMultiplayerAvatarsData(avatarsData: crate::GlobalNamespace::MultiplayerAvatarsData);
            virtual(4) fn add_avatarDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            virtual(2) fn get_activeHand() -> crate::GlobalNamespace::MultiplayerActiveHand;
            virtual(3) fn get_extension() -> __il::Gc<crate::GlobalNamespace::ConnectedPlayerExtension>;
            virtual(1) fn get_isAvatarResolved() -> bool;
            virtual(0) fn get_multiplayerAvatarsData() -> crate::GlobalNamespace::MultiplayerAvatarsData;
            virtual(5) fn remove_avatarDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
        }
    }
}
