use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ScheduledItem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ScheduledItem", feature = "UnityEngine+UIElements+ScheduledItem")]
    class ScheduledItem: __il::Il2CppObject, contract = ScheduledItem_Methods {
        fields {
            pub timerUpdateStopCondition: __il::Gc<crate::System::Func_1<bool>>,
            pub _startMs_k__BackingField: i64,
            pub _delayMs_k__BackingField: i64,
            pub _intervalMs_k__BackingField: i64,
            pub _endTimeMs_k__BackingField: i64,
        }
        methods {
            ctor fn New(startMs: i64);
            virtual(5) fn OnItemUnscheduled();
            abstract(4) fn PerformTimerUpdate(state: crate::UnityEngine::UIElements::TimerState);
            inst fn ResetStartTime(startMs: i64);
            virtual(6) fn ShouldUnschedule() -> bool;
            inst fn _ctor(startMs: i64) = ".ctor";
            inst fn get_delayMs() -> i64;
            inst fn get_endTimeMs() -> i64;
            inst fn get_intervalMs() -> i64;
            inst fn get_startMs() -> i64;
            inst fn set_delayMs(value: i64);
            inst fn set_intervalMs(value: i64);
            inst fn set_startMs(value: i64);
        }
    }
}
