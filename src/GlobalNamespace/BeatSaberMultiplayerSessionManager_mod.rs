use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaberMultiplayerSessionManager")]
cordl_type! {
    #[il2cpp("", "BeatSaberMultiplayerSessionManager", feature = "BeatSaberMultiplayerSessionManager")]
    class BeatSaberMultiplayerSessionManager: crate::GlobalNamespace::MultiplayerSessionManager_5<crate::GlobalNamespace::NetworkMessageType, __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayerManager>, __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData>, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager,
            crate::GlobalNamespace::IMultiplayerSessionManager_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>,
            crate::GlobalNamespace::IMultiplayerSessionManager_4<__il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayerManager>, __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData>,
            crate::GlobalNamespace::IMultiplayerSessionMessageProcessor_2<crate::GlobalNamespace::NetworkMessageType, __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>,
        }
        fields {
            pub playerAvatarChangedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>,
            pub playerControllerDataChangedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>,
        }
        methods {
            inst fn HandlePlayerAvatarChanged(player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            inst fn HandlePlayerControllerDataChanged(player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            inst fn IMultiplayerSessionManager_BeatSaberConnectedPlayerManager_IBeatSaberConnectedPlayer_BeatSaberConnectedPlayer_BeatSaberPlayerIdentityPacketData__StartSession(connectedPlayerManager: __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayerManager>, multiplayerSessionInitializer: __il::Gc<crate::GlobalNamespace::IMultiplayerSessionManager_1_IMultiplayerSessionInitializer<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>) = "IMultiplayerSessionManager<BeatSaberConnectedPlayerManager,IBeatSaberConnectedPlayer,BeatSaberConnectedPlayer,BeatSaberPlayerIdentityPacketData>.StartSession";
            ctor fn New();
            virtual(59) fn RegisterGameSpecificEventHandlers();
            virtual(60) fn UnregisterGameSpecificEventHandlers();
            inst fn _ctor() = ".ctor";
            inst fn add_playerAvatarChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            inst fn add_playerControllerDataChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            inst fn remove_playerAvatarChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            inst fn remove_playerControllerDataChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
        }
    }
}
