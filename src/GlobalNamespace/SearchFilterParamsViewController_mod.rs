use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SearchFilterParamsViewController")]
cordl_type! {
    #[il2cpp("", "SearchFilterParamsViewController", feature = "SearchFilterParamsViewController")]
    class SearchFilterParamsViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _filterByOwnedToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _filterByNotOwnedToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _filterByCharacteristicToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _beatmapCharacteristicsDropdown: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicsDropdown>,
            pub _filterByDifficultyToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _beatmapDifficultyDropdown: __il::Gc<crate::GlobalNamespace::BeatmapDifficultyDropdown>,
            pub _filterBySongPacksToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _songPacksDropdown: __il::Gc<crate::GlobalNamespace::SongPacksDropdown>,
            pub _filterByNotPlayedYetToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _filterByMinBpmToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _minBpmController: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>,
            pub _filterByMaxBpmToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _maxBpmController: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>,
            pub _filterBySensitivity: __il::Gc<crate::GlobalNamespace::PlayerSensitivityDropdown>,
            pub _forcedSensitivityOptionNotice: __il::Gc<crate::UnityEngine::GameObject>,
            pub _okButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _currentSearchFilter: crate::GlobalNamespace::LevelFilter,
            pub didFinishEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SearchFilterParamsViewController>, crate::GlobalNamespace::LevelFilter>>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleFilterByNotOwnedValueValueChanged(isOn: bool);
            inst fn HandleFilterByOwnedValueValueChanged(isOn: bool);
            inst fn MaxBpmControllerValueDidChange(maxBpmController: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>, value: f32);
            inst fn MinBpmControllerValueDidChange(minBpmController: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>, value: f32);
            ctor fn New();
            inst fn OkButtonPressed();
            inst fn Refresh(filter: __il::ByRef<crate::GlobalNamespace::LevelFilter>);
            inst fn Setup(filter: __il::ByRef<crate::GlobalNamespace::LevelFilter>, notAllowedCharacteristics: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapCharacteristic>>);
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SearchFilterParamsViewController>, crate::GlobalNamespace::LevelFilter>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SearchFilterParamsViewController>, crate::GlobalNamespace::LevelFilter>>);
        }
    }
}
