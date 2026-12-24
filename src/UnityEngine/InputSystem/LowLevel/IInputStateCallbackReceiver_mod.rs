use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+IInputStateCallbackReceiver")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "IInputStateCallbackReceiver", feature = "UnityEngine+InputSystem+LowLevel+IInputStateCallbackReceiver")]
    interface IInputStateCallbackReceiver, contract = IInputStateCallbackReceiver_Methods {
        methods {
            virtual(2) fn GetStateOffsetForEvent(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, offset: __il::ByRefMut<u32>) -> bool;
            virtual(0) fn OnNextUpdate();
            virtual(1) fn OnStateEvent(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr);
        }
    }
}
