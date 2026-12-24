use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IGamePause")]
cordl_type! {
    #[il2cpp("", "IGamePause", feature = "IGamePause")]
    interface IGamePause, contract = IGamePause_Methods {
        methods {
            virtual(7) fn Pause();
            virtual(9) fn Resume();
            virtual(8) fn WillResume();
            virtual(1) fn add_didPauseEvent(value: __il::Gc<crate::System::Action>);
            virtual(5) fn add_didResumeEvent(value: __il::Gc<crate::System::Action>);
            virtual(3) fn add_willResumeEvent(value: __il::Gc<crate::System::Action>);
            virtual(0) fn get_isPaused() -> bool;
            virtual(2) fn remove_didPauseEvent(value: __il::Gc<crate::System::Action>);
            virtual(6) fn remove_didResumeEvent(value: __il::Gc<crate::System::Action>);
            virtual(4) fn remove_willResumeEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
