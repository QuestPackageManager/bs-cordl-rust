use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerResultsViewController")]
cordl_type! {
    #[il2cpp("", "MultiplayerResultsViewController", feature = "MultiplayerResultsViewController")]
    class MultiplayerResultsViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _levelClearedGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _levelFailedGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _levelResultsGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _levelBar: __il::Gc<crate::GlobalNamespace::LevelBar>,
            pub _resultsTableView: __il::Gc<crate::GlobalNamespace::ResultsTableView>,
            pub _backToLobbyButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _backToMenuButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub backToLobbyPressedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerResultsViewController>>>,
            pub backToMenuPressedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerResultsViewController>>>,
        }
        methods {
            inst fn BackToLobbyPressed();
            inst fn BackToMenuPressed();
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn Init(multiplayerResultsData: __il::Gc<crate::GlobalNamespace::MultiplayerResultsData>, beatmapKey: crate::GlobalNamespace::BeatmapKey, showBackToLobbyButton: bool, showBackToMenuButton: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_backToLobbyPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerResultsViewController>>>);
            inst fn add_backToMenuPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerResultsViewController>>>);
            inst fn remove_backToLobbyPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerResultsViewController>>>);
            inst fn remove_backToMenuPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerResultsViewController>>>);
        }
    }
}
