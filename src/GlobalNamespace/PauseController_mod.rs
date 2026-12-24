use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PauseController")]
cordl_type! {
    #[il2cpp("", "PauseController", feature = "PauseController")]
    class PauseController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _pauseMenuManager: __il::Gc<crate::GlobalNamespace::PauseMenuManager>,
            pub _gamePause: __il::Gc<crate::GlobalNamespace::IGamePause>,
            pub _menuButtonTrigger: __il::Gc<crate::GlobalNamespace::IMenuButtonTrigger>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _levelRestartController: __il::Gc<crate::GlobalNamespace::ILevelRestartController>,
            pub _returnToMenuController: __il::Gc<crate::GlobalNamespace::IReturnToMenuController>,
            pub _xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>,
            pub _levelStartController: __il::Gc<crate::GlobalNamespace::ILevelStartController>,
            pub _initData: __il::Gc<crate::GlobalNamespace::PauseController_InitData>,
            pub _commandLineParserResult: crate::BGLib::DotnetExtension::CommandLine::CommandLineParserResult,
            pub didPauseEvent: __il::Gc<crate::System::Action>,
            pub didStartToResumeEvent: __il::Gc<crate::System::Action>,
            pub didResumeEvent: __il::Gc<crate::System::Action>,
            pub canPauseEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Action_1<bool>>>>,
            pub didReturnToMenuEvent: __il::Gc<crate::System::Action>,
            pub _pauseChangedStateTime: f32,
            pub _wantsToPause: bool,
            pub _paused: crate::GlobalNamespace::PauseController_PauseState,
        }
        consts {
            kChangeStateDelaySec: f32 = 0.05f32;
        }
        types {
            #[cfg(feature = "PauseController+InitData")]
            pub InitData = crate::GlobalNamespace::PauseController_InitData;
            #[cfg(feature = "PauseController+PauseState")]
            pub PauseState = crate::GlobalNamespace::PauseController_PauseState;
        }
        methods {
            inst fn GetCanPauseOnXrStateLoss() -> bool;
            inst fn GetDefaultPausedState() -> bool;
            inst fn HadFpfcEnabledAtInit() -> bool;
            inst fn HandleLevelDidStart();
            inst fn HandleMenuButtonTriggered();
            inst fn HandlePauseMenuManagerDidFinishResumeAnimation();
            inst fn HandlePauseMenuManagerDidPressMenuButton();
            inst fn HandlePauseMenuManagerDidPressRestartButton();
            inst fn HandlePauseMenuManagerDidStartResumeAnimation();
            inst fn HandleSystemStateChange(eventType: crate::GlobalNamespace::XRSystemEventType);
            ctor fn New();
            inst fn OnApplicationPause(pauseStatus: bool);
            inst fn OnDestroy();
            inst fn Pause();
            inst fn PauseGameOnStartupIfItShouldBePaused();
            inst fn Restart();
            inst fn Resume();
            inst fn Start();
            inst fn TogglePause();
            inst fn _ctor() = ".ctor";
            inst fn add_canPauseEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Action_1<bool>>>>);
            inst fn add_didPauseEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didResumeEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didReturnToMenuEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didStartToResumeEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_canChangePauseState() -> bool;
            inst fn get_canPause() -> bool;
            inst fn get_wantsToPause() -> bool;
            inst fn remove_canPauseEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Action_1<bool>>>>);
            inst fn remove_didPauseEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didResumeEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didReturnToMenuEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didStartToResumeEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_PauseController+InitData")]
cordl_type! {
    #[il2cpp("", "PauseController/InitData", feature = "PauseController+InitData")]
    class PauseController_InitData: __il::Il2CppObject {
        fields {
            pub startPaused: bool,
            pub fpfcEnabled: bool,
            pub shouldPauseOnXrStateLoss: bool,
        }
        methods {
            ctor fn New(startPaused: bool, fpfcEnabled: bool, shouldPauseOnXrStateLoss: bool);
            inst fn _ctor(startPaused: bool, fpfcEnabled: bool, shouldPauseOnXrStateLoss: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PauseController+PauseState")]
cordl_type! {
    #[il2cpp("", "PauseController/PauseState")]
    enum PauseController_PauseState: i32 {
        Paused = 0i32,
        Playing = 2i32,
        Resuming = 1i32,
    }
}
