use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+ICustomDeviceReset")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "ICustomDeviceReset", feature = "UnityEngine+InputSystem+LowLevel+ICustomDeviceReset")]
    interface ICustomDeviceReset, contract = ICustomDeviceReset_Methods {
        methods {
            virtual(0) fn Reset();
        }
    }
}
