use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+TouchControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "TouchControl", feature = "UnityEngine+InputSystem+Controls+TouchControl")]
    class TouchControl: crate::UnityEngine::InputSystem::InputControl_1<crate::UnityEngine::InputSystem::LowLevel::TouchState> {
        fields {
            pub _press_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::TouchPressControl>,
            pub _displayIndex_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>,
            pub _touchId_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>,
            pub _position_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>,
            pub _delta_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::DeltaControl>,
            pub _pressure_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _radius_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>,
            pub _phase_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::TouchPhaseControl>,
            pub _indirectTouch_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _tap_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _tapCount_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>,
            pub _startTime_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::DoubleControl>,
            pub _startPosition_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            virtual(17) fn ReadUnprocessedValueFromState(statePtr: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::InputSystem::LowLevel::TouchState;
            virtual(18) fn WriteValueIntoState(value: crate::UnityEngine::InputSystem::LowLevel::TouchState, statePtr: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_delta() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::DeltaControl>;
            inst fn get_displayIndex() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            inst fn get_indirectTouch() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_isInProgress() -> bool;
            inst fn get_phase() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::TouchPhaseControl>;
            inst fn get_position() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>;
            inst fn get_press() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::TouchPressControl>;
            inst fn get_pressure() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_radius() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>;
            inst fn get_startPosition() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>;
            inst fn get_startTime() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::DoubleControl>;
            inst fn get_tap() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_tapCount() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            inst fn get_touchId() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            inst fn set_delta(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::DeltaControl>);
            inst fn set_displayIndex(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>);
            inst fn set_indirectTouch(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_phase(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::TouchPhaseControl>);
            inst fn set_position(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>);
            inst fn set_press(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::TouchPressControl>);
            inst fn set_pressure(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_radius(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>);
            inst fn set_startPosition(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>);
            inst fn set_startTime(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::DoubleControl>);
            inst fn set_tap(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_tapCount(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>);
            inst fn set_touchId(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>);
        }
    }
}
