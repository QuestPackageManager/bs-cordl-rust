use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Clickable")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Clickable", feature = "UnityEngine+UIElements+Clickable")]
    class Clickable: crate::UnityEngine::UIElements::PointerManipulator {
        fields {
            pub clickedWithEventInfo: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::EventBase>>>,
            pub clicked: __il::Gc<crate::System::Action>,
            pub m_Delay: i64,
            pub m_Interval: i64,
            pub _active_k__BackingField: bool,
            pub _lastMousePosition_k__BackingField: crate::UnityEngine::Vector2,
            pub m_ActivePointerId: i32,
            pub m_AcceptClicksIfDisabled: bool,
            pub m_Repeater: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
            pub m_PendingActivePseudoStateReset: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
        }
        methods {
            inst fn ContainsPointer(pointerId: i32) -> bool;
            inst fn Invoke(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn IsRepeatable() -> bool;
            ctor fn New_Action2(handler: __il::Gc<crate::System::Action>);
            ctor fn New_Action_1_1(handler: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::EventBase>>>);
            ctor fn New_Action_i64_i64_0(handler: __il::Gc<crate::System::Action>, delay: i64, interval: i64);
            inst fn OnPointerCancel(evt: __il::Gc<crate::UnityEngine::UIElements::PointerCancelEvent>);
            inst fn OnPointerCaptureOut(evt: __il::Gc<crate::UnityEngine::UIElements::PointerCaptureOutEvent>);
            inst fn OnPointerDown(evt: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>);
            inst fn OnPointerMove(evt: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn OnPointerUp(evt: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            inst fn OnTimer(timerState: crate::UnityEngine::UIElements::TimerState);
            virtual(11) fn ProcessCancelEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, pointerId: i32);
            virtual(8) fn ProcessDownEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, localPosition: crate::UnityEngine::Vector2, pointerId: i32);
            virtual(9) fn ProcessMoveEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, localPosition: crate::UnityEngine::Vector2);
            virtual(10) fn ProcessUpEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, localPosition: crate::UnityEngine::Vector2, pointerId: i32);
            virtual(5) fn RegisterCallbacksOnTarget();
            inst fn ResetActivePseudoState();
            inst fn SimulateSingleClick(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, delayMs: i32);
            virtual(6) fn UnregisterCallbacksFromTarget();
            inst fn _ctor_Action2(handler: __il::Gc<crate::System::Action>) = ".ctor";
            inst fn _ctor_Action_1_1(handler: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::EventBase>>>) = ".ctor";
            inst fn _ctor_Action_i64_i64_0(handler: __il::Gc<crate::System::Action>, delay: i64, interval: i64) = ".ctor";
            inst fn add_clicked(value: __il::Gc<crate::System::Action>);
            inst fn add_clickedWithEventInfo(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::EventBase>>>);
            inst fn get_CallbackOptions() -> crate::UnityEngine::UIElements::CallbackOptions;
            inst fn get_acceptClicksIfDisabled() -> bool;
            inst fn get_active() -> bool;
            inst fn get_lastMousePosition() -> crate::UnityEngine::Vector2;
            inst fn remove_clicked(value: __il::Gc<crate::System::Action>);
            inst fn remove_clickedWithEventInfo(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::EventBase>>>);
            inst fn set_acceptClicksIfDisabled(value: bool);
            inst fn set_active(value: bool);
            inst fn set_lastMousePosition(value: crate::UnityEngine::Vector2);
        }
    }
}
