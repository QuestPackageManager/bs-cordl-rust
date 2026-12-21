use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TimerEventScheduler")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TimerEventScheduler", feature = "UnityEngine+UIElements+TimerEventScheduler")]
    class TimerEventScheduler: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::IScheduler,
        }
        fields {
            pub m_ScheduledItems: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::ScheduledItem>>>,
            pub m_TransactionMode: bool,
            pub m_ScheduleTransactions: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::ScheduledItem>>>,
            pub m_UnscheduleTransactions: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::UIElements::ScheduledItem>>>,
            pub disableThrottling: bool,
            pub m_LastUpdatedIndex: i32,
            pub frameCount: i64,
        }
        methods {
            ctor fn New();
            inst fn PrivateUnSchedule(sItem: __il::Gc<crate::UnityEngine::UIElements::ScheduledItem>) -> bool;
            inst fn RemovedScheduledItemAt(index: i32) -> bool;
            inst fn Schedule(item: __il::Gc<crate::UnityEngine::UIElements::ScheduledItem>);
            inst fn Unschedule(item: __il::Gc<crate::UnityEngine::UIElements::ScheduledItem>);
            inst fn UpdateScheduledEvents();
            inst fn _ctor() = ".ctor";
            inst fn get_FrameCount() -> i64;
            inst fn set_FrameCount(value: i64);
        }
    }
}
