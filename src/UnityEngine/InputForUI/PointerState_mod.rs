use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+PointerState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "PointerState", feature = "UnityEngine+InputForUI+PointerState")]
    struct PointerState {
        fields {
            pub _LastPressedButton_k__BackingField: crate::UnityEngine::InputForUI::PointerEvent_Button,
            pub _buttonsState: crate::UnityEngine::InputForUI::PointerEvent_ButtonsState,
            pub _NextPressTime_k__BackingField: crate::Unity::IntegerTime::DiscreteTime,
            pub _ClickCount_k__BackingField: i32,
            pub _LastPosition_k__BackingField: crate::UnityEngine::Vector2,
            pub _LastDisplayIndex_k__BackingField: i32,
            pub _LastPositionValid_k__BackingField: bool,
        }
        methods {
            inst fn OnButtonChange(currentTime: crate::Unity::IntegerTime::DiscreteTime, button: crate::UnityEngine::InputForUI::PointerEvent_Button, previousState: bool, newState: bool);
            inst fn OnButtonDown(currentTime: crate::Unity::IntegerTime::DiscreteTime, button: crate::UnityEngine::InputForUI::PointerEvent_Button);
            inst fn OnButtonUp(currentTime: crate::Unity::IntegerTime::DiscreteTime, button: crate::UnityEngine::InputForUI::PointerEvent_Button);
            inst fn OnMove(currentTime: crate::Unity::IntegerTime::DiscreteTime, position: crate::UnityEngine::Vector2, displayIndex: i32);
            inst fn Reset();
            inst fn get_ButtonsState() -> crate::UnityEngine::InputForUI::PointerEvent_ButtonsState;
            inst fn get_ClickCount() -> i32;
            inst fn get_LastDisplayIndex() -> i32;
            inst fn get_LastPosition() -> crate::UnityEngine::Vector2;
            inst fn get_LastPositionValid() -> bool;
            inst fn get_LastPressedButton() -> crate::UnityEngine::InputForUI::PointerEvent_Button;
            inst fn get_NextPressTime() -> crate::Unity::IntegerTime::DiscreteTime;
            inst fn set_ClickCount(value: i32);
            inst fn set_LastDisplayIndex(value: i32);
            inst fn set_LastPosition(value: crate::UnityEngine::Vector2);
            inst fn set_LastPositionValid(value: bool);
            inst fn set_LastPressedButton(value: crate::UnityEngine::InputForUI::PointerEvent_Button);
            inst fn set_NextPressTime(value: crate::Unity::IntegerTime::DiscreteTime);
        }
    }
}
