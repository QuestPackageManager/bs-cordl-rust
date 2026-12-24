use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NetworkPlayersViewController")]
cordl_type! {
    #[il2cpp("", "NetworkPlayersViewController", feature = "NetworkPlayersViewController")]
    class NetworkPlayersViewController: crate::HMUI::ViewController, contract = NetworkPlayersViewController_Methods, marker = UnityObject {
        fields {
            pub _networkPlayersTableView: __il::Gc<crate::GlobalNamespace::NetworkPlayersTableView>,
            pub _refreshIsNeeded: bool,
            pub onJoinRequestEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>,
            pub onInviteRequestEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleInviteRequest(player: __il::Gc<crate::GlobalNamespace::INetworkPlayer>);
            inst fn HandleJoinRequest(player: __il::Gc<crate::GlobalNamespace::INetworkPlayer>);
            inst fn HandlePartyChanged(playerModel: __il::Gc<crate::GlobalNamespace::INetworkPlayerModel>);
            virtual(15) fn NetworkPlayersViewControllerDidActivate(firstActivation: bool, addedToHierarchy: bool);
            virtual(16) fn NetworkPlayersViewControllerDidDeactivate(removedFromHierarchy: bool);
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn Refresh();
            inst fn _ctor() = ".ctor";
            inst fn add_onInviteRequestEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            inst fn add_onJoinRequestEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            abstract(12) fn get_myPartyTitle() -> __il::Gc<__il::Il2CppString>;
            abstract(14) fn get_networkPlayerModel() -> __il::Gc<crate::GlobalNamespace::INetworkPlayerModel>;
            abstract(13) fn get_otherPlayersTitle() -> __il::Gc<__il::Il2CppString>;
            inst fn remove_onInviteRequestEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
            inst fn remove_onJoinRequestEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::INetworkPlayer>>>);
        }
    }
}
