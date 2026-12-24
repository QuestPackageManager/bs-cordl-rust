use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelSearchViewController")]
cordl_type! {
    #[il2cpp("", "LevelSearchViewController", feature = "LevelSearchViewController")]
    class LevelSearchViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _searchButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _clearFiltersButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _filterParamsText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _filterPlaceholder: __il::Gc<crate::UnityEngine::GameObject>,
            pub _searchTextInputFieldView: __il::Gc<crate::HMUI::InputFieldView>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _songPackMasksModel: __il::Gc<crate::GlobalNamespace::SongPackMasksModel>,
            pub _entitlementModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>,
            pub _beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>,
            pub _uiKeyboardManager: __il::Gc<crate::GlobalNamespace::UIKeyboardManager>,
            pub didPressSearchButtonEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelSearchViewController>, crate::GlobalNamespace::LevelFilter>>,
            pub didFilterBeatmapLevelCollectionEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, crate::GlobalNamespace::LevelSelectionOptions>>,
            pub didStartLoadingEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelSearchViewController>>>,
            pub _beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>,
            pub _preferredBeatmapCharacteristic: crate::System::Nullable_1<crate::GlobalNamespace::BeatmapCharacteristic>,
            pub _preferredBeatmapDifficulty: crate::System::Nullable_1<crate::GlobalNamespace::BeatmapDifficulty>,
            pub _currentSearchFilter: crate::GlobalNamespace::LevelFilter,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _beatmapLevelPacks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
        }
        consts {
            kFilterByNotOwnedSongsLocalizationKey: &'static str = "FILTER_BY_NOT_OWNED_SONGS";
            kFilterByNotPlayedYetLocalizationKey: &'static str = "FILTER_BY_NOT_PLAYED_YET";
            kFilterByOwnedSongsLocalizationKey: &'static str = "FILTER_BY_OWNED_SONGS";
            kMaxBpmLocalizationKey: &'static str = "MAX_BPM";
            kMinBpmLocalizationKey: &'static str = "MIN_BPM";
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn IsFilteringPlayCounts() -> bool;
            static fn LocalizedLevelFilterParamsDescription(filter: __il::ByRef<crate::GlobalNamespace::LevelFilter>, songPackMasksModel: __il::Gc<crate::GlobalNamespace::SongPackMasksModel>, characteristics: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::GlobalNamespace::BeatmapCharacteristic>>, isPlayerSensitivityForced: bool) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn RefreshAsync();
            inst fn Refresh_0() = "Refresh";
            inst fn Refresh_ByRef1(filter: __il::ByRef<crate::GlobalNamespace::LevelFilter>) = "Refresh";
            inst fn ResetAllFilterSettings(onlyFavorites: bool);
            inst fn ResetFilter(onlyFavorites: bool);
            inst fn ResetOptionFilterSettings(onlyFavorites: bool);
            inst fn ResetTextFilterSettings(text: __il::Gc<__il::Il2CppString>);
            inst fn SearchTextInputFieldViewOnValueChanged(inputFieldView: __il::Gc<crate::HMUI::InputFieldView>);
            inst fn Setup(beatmapLevelPacks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
            inst fn _DidActivate_b__35_0() = "<DidActivate>b__35_0";
            inst fn _DidActivate_b__35_1() = "<DidActivate>b__35_1";
            static fn _LocalizedLevelFilterParamsDescription_g__Append_42_0(sb: __il::Gc<crate::System::Text::StringBuilder>, value: __il::Gc<__il::Il2CppString>) = "<LocalizedLevelFilterParamsDescription>g__Append|42_0";
            inst fn _ctor() = ".ctor";
            inst fn add_didFilterBeatmapLevelCollectionEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, crate::GlobalNamespace::LevelSelectionOptions>>);
            inst fn add_didPressSearchButtonEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelSearchViewController>, crate::GlobalNamespace::LevelFilter>>);
            inst fn add_didStartLoadingEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelSearchViewController>>>);
            inst fn remove_didFilterBeatmapLevelCollectionEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, crate::GlobalNamespace::LevelSelectionOptions>>);
            inst fn remove_didPressSearchButtonEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelSearchViewController>, crate::GlobalNamespace::LevelFilter>>);
            inst fn remove_didStartLoadingEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelSearchViewController>>>);
        }
    }
}
