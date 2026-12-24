use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TutorialController")]
cordl_type! {
    #[il2cpp("", "TutorialController", feature = "TutorialController")]
    class TutorialController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ILevelStartController,
        }
        fields {
            pub _tutorialSongController: __il::Gc<crate::GlobalNamespace::TutorialSongController>,
            pub _introTutorialController: __il::Gc<crate::GlobalNamespace::IntroTutorialController>,
            pub _audioFading: __il::Gc<crate::GlobalNamespace::AudioFading>,
            pub _tutorialIntroStartedSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _tutorialFinishedSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _pauseController: __il::Gc<crate::GlobalNamespace::PauseController>,
            pub _tutorialSceneSetupData: __il::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupData>,
            pub levelDidStartEvent: __il::Gc<crate::System::Action>,
            pub _doingOutroTransition: bool,
        }
        methods {
            inst fn HandleIntroTutorialDidFinishEvent();
            inst fn HandlePauseControllerCanPause(canPause: __il::Gc<crate::System::Action_1<bool>>);
            inst fn HandleTutorialSongControllerSongDidFinishEvent();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OutroCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_levelDidStartEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_levelDidStartEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
