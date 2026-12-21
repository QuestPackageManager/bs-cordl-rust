use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TimerState")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TimerState", feature = "UnityEngine+UIElements+TimerState")]
    struct TimerState {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::TimerState>,
        }
        fields {
            pub _start_k__BackingField: i64,
            pub _now_k__BackingField: i64,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TimerState1(other: crate::UnityEngine::UIElements::TimerState) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_deltaTime() -> i64;
            inst fn get_now() -> i64;
            inst fn get_start() -> i64;
            inst fn set_now(value: i64);
            inst fn set_start(value: i64);
        }
    }
}
