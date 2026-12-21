use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaberConnectedPlayerManager")]
cordl_type! {
    #[il2cpp("", "BeatSaberConnectedPlayerManager", feature = "BeatSaberConnectedPlayerManager")]
    class BeatSaberConnectedPlayerManager: crate::GlobalNamespace::ConnectedPlayerManager_3<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData> {
        fields {
            pub playerAvatarChangedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>,
            pub playerControllerDataChangedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>,
            pub _localPlayerAvatars: crate::GlobalNamespace::MultiplayerAvatarsData,
            pub _localPlayerActiveHand: crate::GlobalNamespace::MultiplayerActiveHand,
            pub _beatSaberMessageSerializer: __il::Gc<crate::GlobalNamespace::NetworkPacketSerializer_2<crate::GlobalNamespace::BeatSaberConnectedPlayerManager_BeatSaberMessageType, __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>,
        }
        types {
            #[cfg(feature = "BeatSaberConnectedPlayerManager+BeatSaberMessageType")]
            pub BeatSaberMessageType = crate::GlobalNamespace::BeatSaberConnectedPlayerManager_BeatSaberMessageType;
        }
        methods {
            virtual(9) fn DisposeGameSpecificResources();
            virtual(6) fn HandleGameSpecificConnected();
            virtual(7) fn HandleGameSpecificPlayerAdded(player: __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>);
            virtual(8) fn HandleGameSpecificPlayerIdentityUpdate(identityData: crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData, iPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            inst fn HandlePlayerAvatarUpdate(packet: __il::Gc<crate::GlobalNamespace::PlayerAvatarPacket>, iPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            inst fn HandlePlayerControllerDataUpdate(packet: __il::Gc<crate::GlobalNamespace::PlayerControllerDataPacket>, iPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            ctor fn New_IConnectionManager_IConnectedPlayerFactory_3_0(connectionManager: __il::Gc<crate::GlobalNamespace::IConnectionManager>, connectedPlayerFactory: __il::Gc<crate::GlobalNamespace::IConnectedPlayerFactory_3<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData>>);
            ctor fn New_ITimeProvider_ITaskUtility_IConnectionManager_IConnectedPlayerFactory_3_1(timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>, taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>, connectionManager: __il::Gc<crate::GlobalNamespace::IConnectionManager>, connectedPlayerFactory: __il::Gc<crate::GlobalNamespace::IConnectedPlayerFactory_3<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData>>);
            inst fn SetLocalPlayerActiveHand(activeHand: crate::GlobalNamespace::MultiplayerActiveHand);
            inst fn SetLocalPlayerAvatar(multiplayerAvatarsData: crate::GlobalNamespace::MultiplayerAvatarsData);
            inst fn _ctor_IConnectionManager_IConnectedPlayerFactory_3_0(connectionManager: __il::Gc<crate::GlobalNamespace::IConnectionManager>, connectedPlayerFactory: __il::Gc<crate::GlobalNamespace::IConnectedPlayerFactory_3<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData>>) = ".ctor";
            inst fn _ctor_ITimeProvider_ITaskUtility_IConnectionManager_IConnectedPlayerFactory_3_1(timeProvider: __il::Gc<crate::BGNet::Core::ITimeProvider>, taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>, connectionManager: __il::Gc<crate::GlobalNamespace::IConnectionManager>, connectedPlayerFactory: __il::Gc<crate::GlobalNamespace::IConnectedPlayerFactory_3<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayer>, crate::GlobalNamespace::BeatSaberPlayerIdentityPacketData>>) = ".ctor";
            inst fn add_playerAvatarChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            inst fn add_playerControllerDataChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            inst fn remove_playerAvatarChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
            inst fn remove_playerControllerDataChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>);
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaberConnectedPlayerManager+BeatSaberMessageType")]
cordl_type! {
    #[il2cpp("", "BeatSaberConnectedPlayerManager/BeatSaberMessageType")]
    enum BeatSaberConnectedPlayerManager_BeatSaberMessageType: u8 {
        PlayerAvatarUpdate = 0u8,
        PlayerColorSchemeUpdate = 2u8,
        PlayerControllerDataUpdate = 1u8,
    }
}
