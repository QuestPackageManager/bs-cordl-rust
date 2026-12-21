use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLevelSelectionFlowCoordinator")]
cordl_type! {
    #[il2cpp("", "MultiplayerLevelSelectionFlowCoordinator", feature = "MultiplayerLevelSelectionFlowCoordinator")]
    class MultiplayerLevelSelectionFlowCoordinator: crate::GlobalNamespace::LevelSelectionFlowCoordinator {
        fields {
            pub _notAllowedCharacteristics: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>,
            pub _lobbyGameStateController: __il::Gc<crate::GlobalNamespace::ILobbyGameStateController>,
            pub didSelectLevelEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelSelectionFlowCoordinator_State>>>,
            pub didFinishedEvent: __il::Gc<crate::System::Action>,
            pub _actionButtonText: __il::Gc<__il::Il2CppString>,
            pub _titleText: __il::Gc<__il::Il2CppString>,
            pub _songPackMask: crate::GlobalNamespace::SongPackMask,
            pub _allowedBeatmapDifficultyMask: crate::GlobalNamespace::BeatmapDifficultyMask,
            pub _state: __il::Gc<crate::GlobalNamespace::LevelSelectionFlowCoordinator_State>,
            pub _isBeingFinished: bool,
        }
        methods {
            virtual(26) fn ActionButtonWasPressed();
            virtual(10) fn BackButtonWasPressed(topViewController: __il::Gc<crate::HMUI::ViewController>);
            inst fn DismissViewControllersAndFinish();
            inst fn HandleLobbyGameStateControllerGameStarted(levelGameplaySetupData: __il::Gc<crate::GlobalNamespace::ILevelGameplaySetupData>);
            inst fn HandleLobbyGameStateControllerLobbyDisconnected();
            virtual(25) fn LevelSelectionFlowCoordinatorTopViewControllerWillChange(oldViewController: __il::Gc<crate::HMUI::ViewController>, newViewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            ctor fn New();
            inst fn Setup(state: __il::Gc<crate::GlobalNamespace::LevelSelectionFlowCoordinator_State>, songPackMask: crate::GlobalNamespace::SongPackMask, allowedBeatmapDifficultyMask: crate::GlobalNamespace::BeatmapDifficultyMask, actionText: __il::Gc<__il::Il2CppString>, titleText: __il::Gc<__il::Il2CppString>);
            virtual(7) fn TransitionDidFinish();
            virtual(6) fn TransitionDidStart();
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didSelectLevelEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelSelectionFlowCoordinator_State>>>);
            virtual(17) fn get_actionButtonText() -> __il::Gc<__il::Il2CppString>;
            virtual(21) fn get_allowedBeatmapDifficultyMask() -> crate::GlobalNamespace::BeatmapDifficultyMask;
            virtual(19) fn get_enableCustomLevels() -> bool;
            virtual(15) fn get_hidePacksIfOneOrNone() -> bool;
            virtual(16) fn get_hidePracticeButton() -> bool;
            virtual(18) fn get_mainTitle() -> __il::Gc<__il::Il2CppString>;
            virtual(22) fn get_notAllowedCharacteristics() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>;
            virtual(14) fn get_showBackButtonForMainViewController() -> bool;
            virtual(20) fn get_songPackMask() -> crate::GlobalNamespace::SongPackMask;
            inst fn remove_didFinishedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didSelectLevelEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::LevelSelectionFlowCoordinator_State>>>);
        }
    }
}
