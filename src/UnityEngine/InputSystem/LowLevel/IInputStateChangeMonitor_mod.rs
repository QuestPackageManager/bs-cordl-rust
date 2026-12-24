use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+IInputStateChangeMonitor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "IInputStateChangeMonitor", feature = "UnityEngine+InputSystem+LowLevel+IInputStateChangeMonitor")]
    interface IInputStateChangeMonitor, contract = IInputStateChangeMonitor_Methods {
        methods {
            virtual(0) fn NotifyControlStateChanged(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, _cordl_time: f64, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, monitorIndex: i64);
            virtual(1) fn NotifyTimerExpired(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, _cordl_time: f64, monitorIndex: i64, timerIndex: i32);
        }
    }
}
