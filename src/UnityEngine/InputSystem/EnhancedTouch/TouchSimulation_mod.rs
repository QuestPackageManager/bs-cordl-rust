use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+EnhancedTouch+TouchSimulation")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.EnhancedTouch", "TouchSimulation", feature = "UnityEngine+InputSystem+EnhancedTouch+TouchSimulation")]
    class TouchSimulation: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor,
        }
        fields {
            pub _simulatedTouchscreen_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Touchscreen>,
            pub m_NumPointers: i32,
            pub m_Pointers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::Pointer>>>,
            pub m_CurrentPositions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>,
            pub m_CurrentDisplayIndices: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_Touches: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>>>,
            pub m_TouchIds: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_LastTouchId: i32,
            pub m_OnDeviceChange: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::InputDeviceChange>>,
            pub m_OnEvent: __il::Gc<crate::System::Action_2<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, __il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>,
        }
        methods {
            inst fn AddPointer(pointer: __il::Gc<crate::UnityEngine::InputSystem::Pointer>);
            static fn Destroy();
            static fn Disable();
            static fn Enable();
            inst fn InstallStateChangeMonitors(startIndex: i32);
            ctor fn New();
            inst fn OnDeviceChange(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, change: crate::UnityEngine::InputSystem::InputDeviceChange);
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnEvent(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn OnSourceControlChangedValue(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, _cordl_time: f64, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, sourceDeviceAndButtonIndex: i64);
            inst fn RemovePointer(pointer: __il::Gc<crate::UnityEngine::InputSystem::Pointer>);
            inst fn UninstallStateChangeMonitors(startIndex: i32);
            inst fn UnityEngine_InputSystem_LowLevel_IInputStateChangeMonitor_NotifyControlStateChanged(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, _cordl_time: f64, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, monitorIndex: i64) = "UnityEngine.InputSystem.LowLevel.IInputStateChangeMonitor.NotifyControlStateChanged";
            inst fn UnityEngine_InputSystem_LowLevel_IInputStateChangeMonitor_NotifyTimerExpired(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, _cordl_time: f64, monitorIndex: i64, timerIndex: i32) = "UnityEngine.InputSystem.LowLevel.IInputStateChangeMonitor.NotifyTimerExpired";
            inst fn UpdateTouch(touchIndex: i32, pointerIndex: i32, phase: crate::UnityEngine::InputSystem::TouchPhase, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr);
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::UnityEngine::InputSystem::EnhancedTouch::TouchSimulation>;
            inst fn get_simulatedTouchscreen() -> __il::Gc<crate::UnityEngine::InputSystem::Touchscreen>;
            inst fn set_simulatedTouchscreen(value: __il::Gc<crate::UnityEngine::InputSystem::Touchscreen>);
        }
    }
}
