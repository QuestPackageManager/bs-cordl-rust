use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelFilteringNavigationController")]
cordl_type! {
    #[il2cpp("", "LevelFilteringNavigationController", feature = "LevelFilteringNavigationController")]
    class LevelFilteringNavigationController: crate::HMUI::NavigationController, marker = UnityObject {
        fields {
            pub _emptyFavoritesListInfoPrefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub _emptyCustomSongListInfoPrefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _selectLevelCategoryViewController: __il::Gc<crate::GlobalNamespace::SelectLevelCategoryViewController>,
            pub _annotatedBeatmapLevelCollectionsViewController: __il::Gc<crate::GlobalNamespace::AnnotatedBeatmapLevelCollectionsViewController>,
            pub _levelSearchViewController: __il::Gc<crate::GlobalNamespace::LevelSearchViewController>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub didSelectBeatmapLevelPackEvent: __il::Gc<crate::System::Action_4<__il::Gc<crate::GlobalNamespace::LevelFilteringNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, __il::Gc<crate::UnityEngine::GameObject>, crate::GlobalNamespace::LevelSelectionOptions>>,
            pub didStartLoadingEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelFilteringNavigationController>>>,
            pub didPressAllSongsEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelFilteringNavigationController>>>,
            pub didOpenBeatmapLevelCollectionsEvent: __il::Gc<crate::System::Action>,
            pub didCloseBeatmapLevelCollectionsEvent: __il::Gc<crate::System::Action>,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _currentNoDataInfoPrefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub _levelPackIdToBeSelectedAfterPresent: __il::Gc<__il::Il2CppString>,
            pub _hidePacksIfOneOrNone: bool,
            pub _enableCustomLevels: bool,
            pub _songPackMask: crate::GlobalNamespace::SongPackMask,
            pub _enabledLevelCategories: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory>>,
            pub _ostBeatmapLevelPacks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
            pub _musicPacksBeatmapLevelPacks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
            pub _customLevelPacks: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
            pub _allOfficialBeatmapLevelPacks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
            pub _allBeatmapLevelPacks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleAnnotatedBeatmapLevelCollectionsViewControllerDidCloseBeatmapLevelCollections();
            inst fn HandleAnnotatedBeatmapLevelCollectionsViewControllerDidOpenBeatmapLevelCollections();
            inst fn HandleAnnotatedBeatmapLevelCollectionsViewControllerDidSelectAnnotatedBeatmapLevelCollection(annotatedBeatmapLevelCollection: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>);
            inst fn HandleIncreaseNumberOfGameplays();
            inst fn HandleLevelSearchViewControllerDidFilterBeatmapLevelCollection(annotatedBeatmapLevelCollection: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, options: crate::GlobalNamespace::LevelSelectionOptions);
            inst fn HandleLevelSearchViewControllerDidStartLoading(obj: __il::Gc<crate::GlobalNamespace::LevelSearchViewController>);
            inst fn HandlePlayerDataFavoriteLevelsSetDidChange();
            inst fn HandleSelectLevelCategoryViewControllerDidSelectLevelCategory(viewController: __il::Gc<crate::GlobalNamespace::SelectLevelCategoryViewController>, levelCategory: crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory);
            ctor fn New();
            inst fn ReplaceSecondViewController(viewController: __il::Gc<crate::HMUI::ViewController>);
            inst fn SelectAnnotatedBeatmapLevelCollection(levelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>);
            inst fn Setup(songPackMask: crate::GlobalNamespace::SongPackMask, levelPackToBeSelectedAfterPresent: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, startLevelCategory: crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory, hidePacksIfOneOrNone: bool, enableCustomLevels: bool);
            inst fn SetupBeatmapLevelPacks();
            inst fn ShowPacksInSecondChildController(beatmapLevelPacks: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
            inst fn UpdateCustomSongs();
            inst fn UpdateSecondChildControllerContent(levelCategory: crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory);
            inst fn _SetupBeatmapLevelPacks_b__39_0(pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>) -> bool = "<SetupBeatmapLevelPacks>b__39_0";
            inst fn _SetupBeatmapLevelPacks_b__39_1(pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>) -> bool = "<SetupBeatmapLevelPacks>b__39_1";
            inst fn _ctor() = ".ctor";
            inst fn add_didCloseBeatmapLevelCollectionsEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didOpenBeatmapLevelCollectionsEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didPressAllSongsEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelFilteringNavigationController>>>);
            inst fn add_didSelectBeatmapLevelPackEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<crate::GlobalNamespace::LevelFilteringNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, __il::Gc<crate::UnityEngine::GameObject>, crate::GlobalNamespace::LevelSelectionOptions>>);
            inst fn add_didStartLoadingEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelFilteringNavigationController>>>);
            inst fn get_selectedBeatmapLevelPack() -> __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>;
            inst fn get_selectedLevelCategory() -> crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory;
            inst fn remove_didCloseBeatmapLevelCollectionsEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didOpenBeatmapLevelCollectionsEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didPressAllSongsEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelFilteringNavigationController>>>);
            inst fn remove_didSelectBeatmapLevelPackEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<crate::GlobalNamespace::LevelFilteringNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, __il::Gc<crate::UnityEngine::GameObject>, crate::GlobalNamespace::LevelSelectionOptions>>);
            inst fn remove_didStartLoadingEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelFilteringNavigationController>>>);
        }
    }
}
