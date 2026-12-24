use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PauseMenuManager")]
cordl_type! {
    #[il2cpp("", "PauseMenuManager", feature = "PauseMenuManager")]
    class PauseMenuManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _pauseAnimationController: __il::Gc<crate::GlobalNamespace::PauseAnimationController>,
            pub _levelBar: __il::Gc<crate::GlobalNamespace::LevelBar>,
            pub _continueButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _restartButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _backButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _backButtonText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _pauseContainerTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _menuControllersParent: __il::Gc<crate::UnityEngine::GameObject>,
            pub _vrPointer: __il::Gc<crate::VRUIControls::VRPointer>,
            pub _initData: __il::Gc<crate::GlobalNamespace::PauseMenuManager_InitData>,
            pub _environmentSpawnRotation: __il::Gc<crate::GlobalNamespace::EnvironmentSpawnRotation>,
            pub _vrPlatformHelper: __il::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
            pub didPressContinueButtonEvent: __il::Gc<crate::System::Action>,
            pub didPressMenuButtonEvent: __il::Gc<crate::System::Action>,
            pub didPressRestartButtonEvent: __il::Gc<crate::System::Action>,
            pub didStartResumeAnimationEvent: __il::Gc<crate::System::Action>,
            pub didFinishResumeAnimationEvent: __il::Gc<crate::System::Action>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _disabledInteractionRemainingTime: f32,
        }
        consts {
            kDisabledInteractionDuration: f32 = 0.2f32;
        }
        types {
            #[cfg(feature = "PauseMenuManager+InitData")]
            pub InitData = crate::GlobalNamespace::PauseMenuManager_InitData;
        }
        methods {
            inst fn Awake();
            inst fn ContinueButtonPressed();
            inst fn HandleResumeFromPauseAnimationDidFinish();
            inst fn MenuButtonPressed();
            ctor fn New();
            inst fn OnDestroy();
            inst fn RestartButtonPressed();
            inst fn ShowMenu();
            inst fn Start();
            inst fn StartResumeAnimation();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishResumeAnimationEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didPressContinueButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didPressMenuButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didPressRestartButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didStartResumeAnimationEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didFinishResumeAnimationEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didPressContinueButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didPressMenuButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didPressRestartButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didStartResumeAnimationEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_PauseMenuManager+InitData")]
cordl_type! {
    #[il2cpp("", "PauseMenuManager/InitData", feature = "PauseMenuManager+InitData")]
    class PauseMenuManager_InitData: __il::Il2CppObject {
        fields {
            pub backButtonText: __il::Gc<__il::Il2CppString>,
            pub beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub showRestartButton: bool,
            pub showLevelBar: bool,
        }
        methods {
            ctor fn New(backButtonText: __il::Gc<__il::Il2CppString>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, showRestartButton: bool, showLevelBar: bool);
            inst fn _ctor(backButtonText: __il::Gc<__il::Il2CppString>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, showRestartButton: bool, showLevelBar: bool) = ".ctor";
        }
    }
}
