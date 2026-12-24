use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBeatSaberMultiplayerSessionManager")]
cordl_type! {
    #[il2cpp("", "IBeatSaberMultiplayerSessionManager", feature = "IBeatSaberMultiplayerSessionManager")]
    interface IBeatSaberMultiplayerSessionManager, contract = IBeatSaberMultiplayerSessionManager_Methods {
        implements {
            crate::GlobalNamespace::IMultiplayerSessionManager_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>,
            crate::GlobalNamespace::IMultiplayerSessionManager_4<__il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayerManager>, __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData>,
            crate::GlobalNamespace::IMultiplayerSessionMessageProcessor_2<crate::GlobalNamespace::NetworkMessageType, __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>,
        }
        methods {
            virtual(0) fn add_playerAvatarChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            virtual(2) fn add_playerControllerDataChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            virtual(1) fn remove_playerAvatarChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            virtual(3) fn remove_playerControllerDataChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
        }
    }
}
