use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IVisualElementScheduler")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IVisualElementScheduler", feature = "UnityEngine+UIElements+IVisualElementScheduler")]
    interface IVisualElementScheduler, contract = IVisualElementScheduler_Methods {
        methods {
            virtual(1) fn Execute_Action1(updateEvent: __il::Gc<crate::System::Action>) -> __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem> = "Execute";
            virtual(0) fn Execute_Action_1_0(timerUpdateEvent: __il::Gc<crate::System::Action_1<crate::UnityEngine::UIElements::TimerState>>) -> __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem> = "Execute";
        }
    }
}
