use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BaseNetworkPlayerModel")]
cordl_type! {
    #[il2cpp("", "BaseNetworkPlayerModel", feature = "BaseNetworkPlayerModel")]
    class BaseNetworkPlayerModel: crate::GlobalNamespace::StandaloneMonobehavior, contract = BaseNetworkPlayerModel_Methods, marker = UnityObject {
        implements {
            crate::GlobalNamespace::INetworkPlayerModel,
        }
        fields {
            pub _connectedPlayerManager: __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayerManager>,
            pub _partyManager: __il::Gc<crate::GlobalNamespace::INetworkPlayerModel>,
            pub _configuration: crate::GlobalNamespace::GameplayServerConfiguration,
            pub _selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask,
            pub _discoveryEnabled_k__BackingField: bool,
            pub connectedPlayerManagerCreatedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>,
            pub connectedPlayerManagerDestroyedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>,
        }
        types {
            #[cfg(feature = "BaseNetworkPlayerModel+PartyConfig")]
            pub PartyConfig = crate::GlobalNamespace::BaseNetworkPlayerModel_PartyConfig;
        }
        methods {
            virtual(60) fn Connected();
            virtual(57) fn ConnectedPlayerManagerChanged();
            virtual(53) fn ConnectionFailed(reason: crate::GlobalNamespace::ConnectionFailedReason);
            inst fn CreateConnectedPlayerManager<T>(initParams: __il::Gc<crate::GlobalNamespace::IConnectionInitParams_1<T>>) -> bool;
            virtual(62) fn CreatePartyConnection<T>(createConfig: __il::Gc<crate::GlobalNamespace::INetworkPlayerModelPartyConfig_1<T>>) -> bool;
            inst fn DestroyConnectedPlayerManager();
            virtual(63) fn DestroyPartyConnection();
            virtual(61) fn Disconnected(disconnectedReason: crate::GlobalNamespace::DisconnectedReason);
            virtual(52) fn GetOtherPlayers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>;
            virtual(51) fn GetPartyPlayers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>;
            inst fn INetworkPlayerModel_get_otherPlayers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>> = "INetworkPlayerModel.get_otherPlayers";
            inst fn Log(message: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            virtual(10) fn OnDestroy();
            virtual(59) fn PartySizeChanged(currentPartySize: i32);
            virtual(54) fn PlayerConnected(player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            virtual(55) fn PlayerDisconnected(player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            virtual(58) fn PlayerOrderChanged(player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            virtual(56) fn PlayerStateChanged(player: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>);
            virtual(9) fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_connectedPlayerManagerCreatedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            inst fn add_connectedPlayerManagerDestroyedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            virtual(48) fn add_inviteRequestedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            virtual(46) fn add_joinRequestedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            virtual(42) fn add_partyChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            virtual(44) fn add_partySizeChangedEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            virtual(40) fn get_configuration() -> crate::GlobalNamespace::GameplayServerConfiguration;
            inst fn get_connectedPlayerManager() -> __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayerManager>;
            virtual(39) fn get_currentPartySize() -> i32;
            virtual(36) fn get_discoveryEnabled() -> bool;
            virtual(38) fn get_hasNetworkingFailed() -> bool;
            inst fn get_isClient() -> bool;
            inst fn get_isConnectedOrConnecting() -> bool;
            inst fn get_isConnectionOwner() -> bool;
            inst fn get_isServer() -> bool;
            virtual(50) fn get_localPlayerIsPartyOwner() -> bool;
            inst fn get_partyManager() -> __il::Gc<crate::GlobalNamespace::INetworkPlayerModel>;
            inst fn get_partyPlayers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>;
            virtual(41) fn get_selectionMask() -> crate::GlobalNamespace::BeatmapLevelSelectionMask;
            inst fn remove_connectedPlayerManagerCreatedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            inst fn remove_connectedPlayerManagerDestroyedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            virtual(49) fn remove_inviteRequestedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            virtual(47) fn remove_joinRequestedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            virtual(43) fn remove_partyChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            virtual(45) fn remove_partySizeChangedEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            virtual(37) fn set_discoveryEnabled(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_BaseNetworkPlayerModel+PartyConfig")]
cordl_type! {
    #[il2cpp("", "BaseNetworkPlayerModel/PartyConfig", feature = "BaseNetworkPlayerModel+PartyConfig")]
    class BaseNetworkPlayerModel_PartyConfig: __il::Il2CppObject {
        fields {
            pub selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask,
            pub configuration: crate::GlobalNamespace::GameplayServerConfiguration,
            pub partyManager: __il::Gc<crate::GlobalNamespace::INetworkPlayerModel>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
