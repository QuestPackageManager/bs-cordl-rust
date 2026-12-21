use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FriendsViewController")]
cordl_type! {
    #[il2cpp("", "FriendsViewController", feature = "FriendsViewController")]
    class FriendsViewController: crate::GlobalNamespace::NetworkPlayersViewController {
        fields {
            pub _enableOpenPartyToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _networkPlayerModel: __il::Gc<crate::GlobalNamespace::PlatformNetworkPlayerModel>,
            pub _networkConfig: __il::Gc<crate::GlobalNamespace::INetworkConfig>,
            pub _toggleBinder: __il::Gc<crate::HMUI::ToggleBinder>,
            pub _allowAnyoneToJoin: bool,
        }
        methods {
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleOpenPartyToggleChanged(openParty: bool);
            virtual(15) fn NetworkPlayersViewControllerDidActivate(firstActivation: bool, addedToHierarchy: bool);
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn RefreshParty(overrideHide: bool);
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_myPartyTitle() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_networkPlayerModel() -> __il::Gc<crate::GlobalNamespace::INetworkPlayerModel>;
            virtual(13) fn get_otherPlayersTitle() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
