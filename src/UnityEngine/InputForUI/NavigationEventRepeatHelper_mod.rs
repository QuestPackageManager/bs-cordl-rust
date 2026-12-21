use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+NavigationEventRepeatHelper")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "NavigationEventRepeatHelper", feature = "UnityEngine+InputForUI+NavigationEventRepeatHelper")]
    class NavigationEventRepeatHelper: __il::Il2CppObject {
        fields {
            pub m_ConsecutiveMoveCount: i32,
            pub m_LastDirection: crate::UnityEngine::InputForUI::NavigationEvent_Direction,
            pub m_PrevActionTime: crate::Unity::IntegerTime::DiscreteTime,
            pub m_InitialRepeatDelay: crate::Unity::IntegerTime::DiscreteTime,
            pub m_ConsecutiveRepeatDelay: crate::Unity::IntegerTime::DiscreteTime,
        }
        methods {
            ctor fn New();
            inst fn Reset();
            inst fn ShouldSendMoveEvent(timestamp: crate::Unity::IntegerTime::DiscreteTime, direction: crate::UnityEngine::InputForUI::NavigationEvent_Direction, axisButtonsWherePressedThisFrame: bool) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
