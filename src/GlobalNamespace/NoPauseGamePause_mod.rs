use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoPauseGamePause")]
cordl_type! {
    #[il2cpp("", "NoPauseGamePause", feature = "NoPauseGamePause")]
    class NoPauseGamePause: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IGamePause,
        }
        fields {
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
