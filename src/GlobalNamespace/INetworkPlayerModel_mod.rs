use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INetworkPlayerModel")]
cordl_type! {
    #[il2cpp("", "INetworkPlayerModel", feature = "INetworkPlayerModel")]
    interface INetworkPlayerModel, contract = INetworkPlayerModel_Methods {
        methods {
            virtual(22) fn CreatePartyConnection<T>(config: __il::Gc<crate::GlobalNamespace::INetworkPlayerModelPartyConfig_1<T>>) -> bool;
            virtual(23) fn DestroyPartyConnection();
            virtual(10) fn add_connectedPlayerManagerCreatedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            virtual(12) fn add_connectedPlayerManagerDestroyedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            virtual(20) fn add_inviteRequestedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            virtual(18) fn add_joinRequestedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            virtual(14) fn add_partyChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            virtual(16) fn add_partySizeChangedEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            virtual(4) fn get_configuration() -> crate::GlobalNamespace::GameplayServerConfiguration;
            virtual(9) fn get_connectedPlayerManager() -> __il::Gc<crate::GlobalNamespace::BeatSaberConnectedPlayerManager>;
            virtual(6) fn get_currentPartySize() -> i32;
            virtual(0) fn get_discoveryEnabled() -> bool;
            virtual(3) fn get_hasNetworkingFailed() -> bool;
            virtual(2) fn get_localPlayerIsPartyOwner() -> bool;
            virtual(8) fn get_otherPlayers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>;
            virtual(7) fn get_partyPlayers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>;
            virtual(5) fn get_selectionMask() -> crate::GlobalNamespace::BeatmapLevelSelectionMask;
            virtual(11) fn remove_connectedPlayerManagerCreatedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            virtual(13) fn remove_connectedPlayerManagerDestroyedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            virtual(21) fn remove_inviteRequestedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            virtual(19) fn remove_joinRequestedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            virtual(15) fn remove_partyChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayerModel>>>);
            virtual(17) fn remove_partySizeChangedEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            virtual(1) fn set_discoveryEnabled(value: bool);
        }
    }
}
