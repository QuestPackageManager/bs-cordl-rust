use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelSelectionNavigationController")]
cordl_type! {
    #[il2cpp("", "LevelSelectionNavigationController", feature = "LevelSelectionNavigationController")]
    class LevelSelectionNavigationController: crate::HMUI::NavigationController {
        fields {
            pub _levelFilteringNavigationController: __il::Gc<crate::GlobalNamespace::LevelFilteringNavigationController>,
            pub _levelCollectionNavigationController: __il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub didChangeLevelDetailContentEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>, crate::GlobalNamespace::StandardLevelDetailViewController_ContentType>>,
            pub didSelectLevelPackEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
            pub didPressActionButtonEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>>>,
            pub didPressPracticeButtonEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>>,
            pub didChangeDifficultyBeatmapEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>>>,
            pub _hidePacksIfOneOrNone: bool,
            pub _hidePracticeButton: bool,
            pub _actionButtonText: __il::Gc<__il::Il2CppString>,
            pub _allowedBeatmapDifficultyMask: crate::GlobalNamespace::BeatmapDifficultyMask,
            pub _notAllowedCharacteristics: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>,
        }
        methods {
            inst fn ClearSelected();
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleLevelCollectionNavigationControllerDidChangeDifficultyBeatmap(viewController: __il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>);
            inst fn HandleLevelCollectionNavigationControllerDidChangeLevelDetailContent(viewController: __il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>, contentType: crate::GlobalNamespace::StandardLevelDetailViewController_ContentType);
            inst fn HandleLevelCollectionNavigationControllerDidPressActionButton(viewController: __il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>);
            inst fn HandleLevelCollectionNavigationControllerDidPressOpenPackButton(viewController: __il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>, beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>);
            inst fn HandleLevelCollectionNavigationControllerDidPressPracticeButton(_cordl__: __il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn HandleLevelCollectionNavigationControllerDidSelectPack(viewController: __il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>, beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>);
            inst fn HandleLevelFilteringNavigationControllerDidCloseBeatmapLevelCollections();
            inst fn HandleLevelFilteringNavigationControllerDidOpenBeatmapLevelCollections();
            inst fn HandleLevelFilteringNavigationControllerDidPressAllSongs(controller: __il::Gc<crate::GlobalNamespace::LevelFilteringNavigationController>);
            inst fn HandleLevelFilteringNavigationControllerDidSelectBeatmapLevelPack(controller: __il::Gc<crate::GlobalNamespace::LevelFilteringNavigationController>, annotatedBeatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, noDataInfoPrefab: __il::Gc<crate::UnityEngine::GameObject>, options: crate::GlobalNamespace::LevelSelectionOptions);
            inst fn HandleLevelFilteringNavigationControllerDidStartLoading(controller: __il::Gc<crate::GlobalNamespace::LevelFilteringNavigationController>);
            ctor fn New();
            inst fn RefreshDetail();
            inst fn Setup(songPackMask: crate::GlobalNamespace::SongPackMask, allowedBeatmapDifficultyMask: crate::GlobalNamespace::BeatmapDifficultyMask, notAllowedCharacteristics: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>, hidePacksIfOneOrNone: bool, hidePracticeButton: bool, actionButtonText: __il::Gc<__il::Il2CppString>, levelPackToBeSelectedAfterPresent: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, startLevelCategory: crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory, beatmapLevelToBeSelectedAfterPresent: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, enableCustomLevels: bool);
            inst fn _ctor() = ".ctor";
            inst fn add_didChangeDifficultyBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>>>);
            inst fn add_didChangeLevelDetailContentEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>, crate::GlobalNamespace::StandardLevelDetailViewController_ContentType>>);
            inst fn add_didPressActionButtonEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>>>);
            inst fn add_didPressPracticeButtonEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>>);
            inst fn add_didSelectLevelPackEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
            inst fn get_beatmapKey() -> crate::GlobalNamespace::BeatmapKey;
            inst fn get_beatmapLevel() -> __il::Gc<crate::GlobalNamespace::BeatmapLevel>;
            inst fn get_selectedBeatmapLevelPack() -> __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>;
            inst fn get_selectedLevelCategory() -> crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory;
            inst fn remove_didChangeDifficultyBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>>>);
            inst fn remove_didChangeLevelDetailContentEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>, crate::GlobalNamespace::StandardLevelDetailViewController_ContentType>>);
            inst fn remove_didPressActionButtonEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>>>);
            inst fn remove_didPressPracticeButtonEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>>);
            inst fn remove_didSelectLevelPackEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
        }
    }
}
