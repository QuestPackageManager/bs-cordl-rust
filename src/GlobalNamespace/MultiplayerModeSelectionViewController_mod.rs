use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerModeSelectionViewController")]
cordl_type! {
    #[il2cpp("", "MultiplayerModeSelectionViewController", feature = "MultiplayerModeSelectionViewController")]
    class MultiplayerModeSelectionViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _quickPlayButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _gameBrowserButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _joinWithCodeButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _createServerButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _maintenanceMessageText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _customServerEndPointText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _networkConfig: __il::Gc<crate::GlobalNamespace::INetworkConfig>,
            pub didFinishEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerModeSelectionViewController>, crate::GlobalNamespace::MultiplayerModeSelectionViewController_MenuButton>>,
        }
        types {
            #[cfg(feature = "MultiplayerModeSelectionViewController+MenuButton")]
            pub MenuButton = crate::GlobalNamespace::MultiplayerModeSelectionViewController_MenuButton;
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn HandleMenuButton(menuButton: crate::GlobalNamespace::MultiplayerModeSelectionViewController_MenuButton);
            ctor fn New();
            inst fn SetData(multiplayerStatusData: __il::Gc<crate::GlobalNamespace::MultiplayerStatusData>);
            inst fn _DidActivate_b__11_0() = "<DidActivate>b__11_0";
            inst fn _DidActivate_b__11_1() = "<DidActivate>b__11_1";
            inst fn _DidActivate_b__11_2() = "<DidActivate>b__11_2";
            inst fn _DidActivate_b__11_3() = "<DidActivate>b__11_3";
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerModeSelectionViewController>, crate::GlobalNamespace::MultiplayerModeSelectionViewController_MenuButton>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MultiplayerModeSelectionViewController>, crate::GlobalNamespace::MultiplayerModeSelectionViewController_MenuButton>>);
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerModeSelectionViewController+MenuButton")]
cordl_type! {
    #[il2cpp("", "MultiplayerModeSelectionViewController/MenuButton")]
    enum MultiplayerModeSelectionViewController_MenuButton: i32 {
        CreateServer = 1i32,
        GameBrowser = 3i32,
        JoinWithCode = 2i32,
        QuickPlay = 0i32,
    }
}
