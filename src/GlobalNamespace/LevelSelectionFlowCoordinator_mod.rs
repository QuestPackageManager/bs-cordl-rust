use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelSelectionFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "LevelSelectionFlowCoordinator", feature = "LevelSelectionFlowCoordinator")]
    class LevelSelectionFlowCoordinator: crate::HMUI::FlowCoordinator, contract = LevelSelectionFlowCoordinator_Methods, marker = UnityObject {
        fields {
            pub playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub levelSelectionNavigationController: __il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>,
            pub _searchFilterParamsViewController: __il::Gc<crate::GlobalNamespace::SearchFilterParamsViewController>,
            pub _levelSearchViewController: __il::Gc<crate::GlobalNamespace::LevelSearchViewController>,
            pub _startState: __il::Gc<crate::GlobalNamespace::LevelSelectionFlowCoordinator_State>,
        }
        consts {
            kTitleFilterParametersLocalizationKey: &'static str = "TITLE_FILTER_PARAMETERS";
        }
        types {
            #[cfg(feature = "LevelSelectionFlowCoordinator+State")]
            pub State = crate::GlobalNamespace::LevelSelectionFlowCoordinator_State;
        }
        methods {
            virtual(26) fn ActionButtonWasPressed();
            inst fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleLevelSearchViewControllerDidPressSearchButton(viewController: __il::Gc<crate::GlobalNamespace::LevelSearchViewController>, filter: crate::GlobalNamespace::LevelFilter);
            virtual(30) fn HandleLevelSelectionNavigationControllerDidChangeDifficultyBeatmap(viewController: __il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>);
            virtual(31) fn HandleLevelSelectionNavigationControllerDidChangeLevelDetailContent(viewController: __il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>, contentType: crate::GlobalNamespace::StandardLevelDetailViewController_ContentType);
            inst fn HandleLevelSelectionNavigationControllerDidPressActionButton(viewController: __il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>);
            virtual(29) fn HandleLevelSelectionNavigationControllerDidPressPracticeButton(viewController: __il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn HandleLevelSelectionNavigationControllerDidSelectPack(viewController: __il::Gc<crate::GlobalNamespace::LevelSelectionNavigationController>, pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>);
            inst fn HandleSearchFilterParamsViewControllerDidFinish(viewController: __il::Gc<crate::GlobalNamespace::SearchFilterParamsViewController>, filter: crate::GlobalNamespace::LevelFilter);
            inst fn IsMainViewController(viewController: __il::Gc<crate::HMUI::ViewController>) -> bool;
            virtual(23) fn LevelSelectionFlowCoordinatorDidActivate(firstActivation: bool, addedToHierarchy: bool);
            virtual(24) fn LevelSelectionFlowCoordinatorDidDeactivate(removedFromHierarchy: bool);
            virtual(25) fn LevelSelectionFlowCoordinatorTopViewControllerWillChange(oldViewController: __il::Gc<crate::HMUI::ViewController>, newViewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            ctor fn New();
            virtual(27) fn PracticeButtonWasPressed();
            inst fn PresentMainViewController(finishedCallback: __il::Gc<crate::System::Action>, animationType: crate::HMUI::ViewController_AnimationType);
            virtual(32) fn Refresh();
            virtual(28) fn SelectionDidChange(pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>);
            inst fn Setup(state: __il::Gc<crate::GlobalNamespace::LevelSelectionFlowCoordinator_State>);
            inst fn TopViewControllerWillChange(oldViewController: __il::Gc<crate::HMUI::ViewController>, newViewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            inst fn _ctor() = ".ctor";
            virtual(17) fn get_actionButtonText() -> __il::Gc<__il::Il2CppString>;
            virtual(21) fn get_allowedBeatmapDifficultyMask() -> crate::GlobalNamespace::BeatmapDifficultyMask;
            virtual(19) fn get_enableCustomLevels() -> bool;
            virtual(15) fn get_hidePacksIfOneOrNone() -> bool;
            virtual(16) fn get_hidePracticeButton() -> bool;
            virtual(12) fn get_initialLeftScreenViewController() -> __il::Gc<crate::HMUI::ViewController>;
            virtual(13) fn get_initialRightScreenViewController() -> __il::Gc<crate::HMUI::ViewController>;
            virtual(11) fn get_initialTopScreenViewController() -> __il::Gc<crate::HMUI::ViewController>;
            inst fn get_isInRootViewController() -> bool;
            virtual(18) fn get_mainTitle() -> __il::Gc<__il::Il2CppString>;
            virtual(22) fn get_notAllowedCharacteristics() -> __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapCharacteristic>>;
            inst fn get_selectedBeatmapKey() -> crate::GlobalNamespace::BeatmapKey;
            inst fn get_selectedBeatmapLevel() -> __il::Gc<crate::GlobalNamespace::BeatmapLevel>;
            inst fn get_selectedBeatmapLevelPack() -> __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>;
            inst fn get_selectedLevelCategory() -> crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory;
            virtual(14) fn get_showBackButtonForMainViewController() -> bool;
            virtual(20) fn get_songPackMask() -> crate::GlobalNamespace::SongPackMask;
        }
    }
}
#[cfg(feature = "cordl_class_LevelSelectionFlowCoordinator+State")]
cordl_type! {
    #[il2cpp("", "LevelSelectionFlowCoordinator/State", feature = "LevelSelectionFlowCoordinator+State")]
    class LevelSelectionFlowCoordinator_State: __il::Il2CppObject {
        fields {
            pub levelCategory: crate::System::Nullable_1<crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory>,
            pub beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>,
            pub beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
        }
        methods {
            ctor fn New_BeatmapLevelPack1(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>);
            ctor fn New_BeatmapLevelPack_BeatmapLevel2(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            ctor fn New_Nullable_1_BeatmapLevelPack_ByRef_BeatmapLevel0(levelCategory: crate::System::Nullable_1<crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory>, beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn _ctor_BeatmapLevelPack1(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>) = ".ctor";
            inst fn _ctor_BeatmapLevelPack_BeatmapLevel2(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>) = ".ctor";
            inst fn _ctor_Nullable_1_BeatmapLevelPack_ByRef_BeatmapLevel0(levelCategory: crate::System::Nullable_1<crate::GlobalNamespace::SelectLevelCategoryViewController_LevelCategory>, beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>) = ".ctor";
        }
    }
}
