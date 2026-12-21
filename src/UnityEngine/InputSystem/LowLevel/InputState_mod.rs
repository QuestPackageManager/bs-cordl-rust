use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputState", feature = "UnityEngine+InputSystem+LowLevel+InputState")]
    class InputState: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputState+StateChangeMonitorDelegate")]
            pub StateChangeMonitorDelegate = crate::UnityEngine::InputSystem::LowLevel::InputState_StateChangeMonitorDelegate;
        }
        methods {
            static fn AddChangeMonitorTimeout(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, monitor: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor>, _cordl_time: f64, monitorIndex: i64, timerIndex: i32);
            static fn AddChangeMonitor_Action_4_i32_Action_4_1(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, valueChangeCallback: __il::Gc<crate::System::Action_4<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, f64, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, i64>>, monitorIndex: i32, timerExpiredCallback: __il::Gc<crate::System::Action_4<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, f64, i64, i32>>) -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor> = "AddChangeMonitor";
            static fn AddChangeMonitor_IInputStateChangeMonitor_i64_u32_0(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, monitor: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor>, monitorIndex: i64, groupIndex: u32) = "AddChangeMonitor";
            static fn Change_InputControl_ByRefMut_InputEventPtr2<TState>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, state: __il::ByRefMut<TState>, updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) = "Change";
            static fn Change_InputControl_TState_InputEventPtr1<TState>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, state: TState, updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) = "Change";
            static fn Change_InputDevice_InputEventPtr0(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType) = "Change";
            static fn IsIntegerFormat(format: crate::UnityEngine::InputSystem::Utilities::FourCC) -> bool;
            static fn RemoveChangeMonitor(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, monitor: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor>, monitorIndex: i64);
            static fn RemoveChangeMonitorTimeout(monitor: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor>, monitorIndex: i64, timerIndex: i32);
            static fn add_onChange(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>);
            static fn get_currentTime() -> f64;
            static fn get_currentUpdateType() -> crate::UnityEngine::InputSystem::LowLevel::InputUpdateType;
            static fn get_updateCount() -> u32;
            static fn remove_onChange(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputState+StateChangeMonitorDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputState/StateChangeMonitorDelegate", feature = "UnityEngine+InputSystem+LowLevel+InputState+StateChangeMonitorDelegate")]
    class InputState_StateChangeMonitorDelegate: __il::Il2CppObject {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor,
        }
        fields {
            pub valueChangeCallback: __il::Gc<crate::System::Action_4<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, f64, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, i64>>,
            pub timerExpiredCallback: __il::Gc<crate::System::Action_4<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, f64, i64, i32>>,
        }
        methods {
            ctor fn New();
            inst fn NotifyControlStateChanged(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, _cordl_time: f64, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, monitorIndex: i64);
            inst fn NotifyTimerExpired(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, _cordl_time: f64, monitorIndex: i64, timerIndex: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
