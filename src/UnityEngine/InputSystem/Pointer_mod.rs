use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Pointer")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "Pointer", feature = "UnityEngine+InputSystem+Pointer")]
    class Pointer: crate::UnityEngine::InputSystem::InputDevice {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateCallbackReceiver,
        }
        fields {
            pub _position_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>,
            pub _delta_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::DeltaControl>,
            pub _radius_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>,
            pub _pressure_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _press_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _displayIndex_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            inst fn OnNextUpdate();
            virtual(19) fn OnRemoved();
            inst fn OnStateEvent(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr);
            inst fn UnityEngine_InputSystem_LowLevel_IInputStateCallbackReceiver_GetStateOffsetForEvent(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, offset: __il::ByRefMut<u32>) -> bool = "UnityEngine.InputSystem.LowLevel.IInputStateCallbackReceiver.GetStateOffsetForEvent";
            inst fn UnityEngine_InputSystem_LowLevel_IInputStateCallbackReceiver_OnNextUpdate() = "UnityEngine.InputSystem.LowLevel.IInputStateCallbackReceiver.OnNextUpdate";
            inst fn UnityEngine_InputSystem_LowLevel_IInputStateCallbackReceiver_OnStateEvent(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) = "UnityEngine.InputSystem.LowLevel.IInputStateCallbackReceiver.OnStateEvent";
            inst fn _ctor() = ".ctor";
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::Pointer>;
            inst fn get_delta() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::DeltaControl>;
            inst fn get_displayIndex() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            inst fn get_position() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>;
            inst fn get_press() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_pressure() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn get_radius() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>;
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::Pointer>);
            inst fn set_delta(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::DeltaControl>);
            inst fn set_displayIndex(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>);
            inst fn set_position(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>);
            inst fn set_press(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_pressure(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
            inst fn set_radius(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>);
        }
    }
}
