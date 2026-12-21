use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TutorialPause")]
cordl_type! {
    #[il2cpp("", "TutorialPause", feature = "TutorialPause")]
    class TutorialPause: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IGamePause,
        }
        fields {
            pub _tutorialSongController: __il::Gc<crate::GlobalNamespace::TutorialSongController>,
            pub _saberManager: __il::Gc<crate::GlobalNamespace::SaberManager>,
            pub _audioListenerController: __il::Gc<crate::GlobalNamespace::AudioListenerController>,
            pub didPauseEvent: __il::Gc<crate::System::Action>,
            pub willResumeEvent: __il::Gc<crate::System::Action>,
            pub didResumeEvent: __il::Gc<crate::System::Action>,
            pub _pause: bool,
        }
        methods {
            ctor fn New();
            inst fn Pause();
            inst fn Resume();
            inst fn WillResume();
            inst fn _ctor() = ".ctor";
            inst fn add_didPauseEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didResumeEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_willResumeEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_isPaused() -> bool;
            inst fn remove_didPauseEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didResumeEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_willResumeEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
