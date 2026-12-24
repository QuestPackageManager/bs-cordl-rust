use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+IInputUpdateCallbackReceiver")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "IInputUpdateCallbackReceiver", feature = "UnityEngine+InputSystem+LowLevel+IInputUpdateCallbackReceiver")]
    interface IInputUpdateCallbackReceiver, contract = IInputUpdateCallbackReceiver_Methods {
        methods {
            virtual(0) fn OnUpdate();
        }
    }
}
