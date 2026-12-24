use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameServersFilterViewController")]
cordl_type! {
    #[il2cpp("", "GameServersFilterViewController", feature = "GameServersFilterViewController")]
    class GameServersFilterViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _filterByDifficultyToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _filterByDifficultyButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _beatmapDifficultyDropdown: __il::Gc<crate::GlobalNamespace::BeatmapDifficultyDropdown>,
            pub _filterByModifiersToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _filterByModifiersButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _gameplayModifiersDropdown: __il::Gc<crate::GlobalNamespace::GameplayModifiersDropdown>,
            pub _filterBySongsToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _filterBySongsButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _songPacksDropdown: __il::Gc<crate::GlobalNamespace::SongPacksDropdown>,
            pub _showFullToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _showPasswordProtectedToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _toggleBinder: __il::Gc<crate::HMUI::ToggleBinder>,
            pub _showInternetGames: bool,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn Refresh(currentFilter: __il::Gc<crate::GlobalNamespace::GameServersFilter>);
            inst fn SetupGameServersFilter(gameServersFilter: __il::Gc<crate::GlobalNamespace::GameServersFilter>);
            inst fn _DidActivate_b__16_0(isOn: bool) = "<DidActivate>b__16_0";
            inst fn _DidActivate_b__16_1(isOn: bool) = "<DidActivate>b__16_1";
            inst fn _DidActivate_b__16_2(isOn: bool) = "<DidActivate>b__16_2";
            inst fn _ctor() = ".ctor";
            inst fn get_gameServersFilter() -> __il::Gc<crate::GlobalNamespace::GameServersFilter>;
        }
    }
}
