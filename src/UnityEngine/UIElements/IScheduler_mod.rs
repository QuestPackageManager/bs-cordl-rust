use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IScheduler")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IScheduler", feature = "UnityEngine+UIElements+IScheduler")]
    interface IScheduler {
        methods {
            virtual(1) fn Schedule(item: __il::Gc<crate::UnityEngine::UIElements::ScheduledItem>);
            virtual(0) fn Unschedule(item: __il::Gc<crate::UnityEngine::UIElements::ScheduledItem>);
            virtual(2) fn UpdateScheduledEvents();
        }
    }
}
