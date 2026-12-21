use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelCollectionNavigationController")]
cordl_type! {
    #[il2cpp("", "LevelCollectionNavigationController", feature = "LevelCollectionNavigationController")]
    class LevelCollectionNavigationController: crate::HMUI::NavigationController {
        fields {
            pub _loadingControl: __il::Gc<crate::GlobalNamespace::LoadingControl>,
            pub _levelCollectionViewController: __il::Gc<crate::GlobalNamespace::LevelCollectionViewController>,
            pub _levelPackDetailViewController: __il::Gc<crate::GlobalNamespace::LevelPackDetailViewController>,
            pub _levelDetailViewController: __il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>,
            pub _timeTweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub didChangeLevelDetailContentEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>, crate::GlobalNamespace::StandardLevelDetailViewController_ContentType>>,
            pub didSelectLevelPackEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
            pub didPressActionButtonEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>>>,
            pub didPressOpenPackButtonEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
            pub didPressPracticeButtonEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>>,
            pub didChangeDifficultyBeatmapEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>>>,
            pub _showPracticeButtonInDetailView: bool,
            pub _actionButtonTextInDetailView: __il::Gc<__il::Il2CppString>,
            pub _levelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>,
            pub _allowedBeatmapDifficultyMask: crate::GlobalNamespace::BeatmapDifficultyMask,
            pub _beatmapLevelToBeSelectedAfterPresent: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub _loading: bool,
            pub _hideDetailViewController: bool,
            pub _notAllowedCharacteristics: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>,
            pub _floatTween: __il::Gc<crate::Tweening::FloatTween>,
        }
        types {
            #[cfg(feature = "LevelCollectionNavigationController+AlphaAnimationType")]
            pub AlphaAnimationType = crate::GlobalNamespace::LevelCollectionNavigationController_AlphaAnimationType;
        }
        methods {
            inst fn AnimateCanvasGroupAlpha(animationType: crate::GlobalNamespace::LevelCollectionNavigationController_AlphaAnimationType);
            inst fn ClearSelected();
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleLevelCollectionViewControllerDidSelectLevel(viewController: __il::Gc<crate::GlobalNamespace::LevelCollectionViewController>, level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn HandleLevelCollectionViewControllerDidSelectPack(viewController: __il::Gc<crate::GlobalNamespace::LevelCollectionViewController>);
            inst fn HandleLevelDetailViewControllerDidChangeDifficultyBeatmap(viewController: __il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>);
            inst fn HandleLevelDetailViewControllerDidPresentContent(viewController: __il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>, contentType: crate::GlobalNamespace::StandardLevelDetailViewController_ContentType);
            inst fn HandleLevelDetailViewControllerDidPressActionButton(viewController: __il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>);
            inst fn HandleLevelDetailViewControllerDidPressOpenLevelPackButton(viewController: __il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>, levelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>);
            inst fn HandleLevelDetailViewControllerDidPressPracticeButton(viewController: __il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn HandleLevelDetailViewControllerLevelFavoriteStatusDidChange(viewController: __il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>, favoriteStatus: bool);
            inst fn HideDetailViewController();
            inst fn HideLoading();
            ctor fn New();
            inst fn PresentDetailViewController(viewController: __il::Gc<crate::HMUI::ViewController>, immediately: bool);
            inst fn PresentViewControllersForLevelCollection();
            inst fn PresentViewControllersForPack();
            inst fn RefreshDetail();
            inst fn SelectLevel(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn SetData(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, showPackHeader: bool, showPracticeButton: bool, actionButtonText: __il::Gc<__il::Il2CppString>, sortAlphabetically: bool, noDataInfoPrefab: __il::Gc<crate::UnityEngine::GameObject>, allowedBeatmapDifficultyMask: crate::GlobalNamespace::BeatmapDifficultyMask, notAllowedCharacteristics: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>, isFiltered: bool);
            inst fn SetDataForLevelCollection(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, showPracticeButton: bool, actionButtonText: __il::Gc<__il::Il2CppString>, noDataInfoPrefab: __il::Gc<crate::UnityEngine::GameObject>, sortBeatmapLevels: bool);
            inst fn SetDataForPack(levelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, showPackHeader: bool, showPracticeButton: bool, actionButtonText: __il::Gc<__il::Il2CppString>, sortBeatmapLevels: bool);
            inst fn ShowLoading();
            inst fn _AnimateCanvasGroupAlpha_b__39_0(f: f32) = "<AnimateCanvasGroupAlpha>b__39_0";
            inst fn _AnimateCanvasGroupAlpha_b__39_1() = "<AnimateCanvasGroupAlpha>b__39_1";
            inst fn _ctor() = ".ctor";
            inst fn add_didChangeDifficultyBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>>>);
            inst fn add_didChangeLevelDetailContentEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>, crate::GlobalNamespace::StandardLevelDetailViewController_ContentType>>);
            inst fn add_didPressActionButtonEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>>>);
            inst fn add_didPressOpenPackButtonEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
            inst fn add_didPressPracticeButtonEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>>);
            inst fn add_didSelectLevelPackEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
            inst fn get_beatmapKey() -> crate::GlobalNamespace::BeatmapKey;
            inst fn get_beatmapLevel() -> __il::Gc<crate::GlobalNamespace::BeatmapLevel>;
            inst fn remove_didChangeDifficultyBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>>>);
            inst fn remove_didChangeLevelDetailContentEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>, crate::GlobalNamespace::StandardLevelDetailViewController_ContentType>>);
            inst fn remove_didPressActionButtonEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>>>);
            inst fn remove_didPressOpenPackButtonEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
            inst fn remove_didPressPracticeButtonEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>>);
            inst fn remove_didSelectLevelPackEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::LevelCollectionNavigationController>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
        }
    }
}
#[cfg(feature = "cordl_class_LevelCollectionNavigationController+AlphaAnimationType")]
cordl_type! {
    #[il2cpp("", "LevelCollectionNavigationController/AlphaAnimationType")]
    enum LevelCollectionNavigationController_AlphaAnimationType: i32 {
        In = 0i32,
        Out = 1i32,
    }
}
