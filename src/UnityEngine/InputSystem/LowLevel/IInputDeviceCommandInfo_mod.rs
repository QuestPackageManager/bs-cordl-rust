use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+IInputDeviceCommandInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "IInputDeviceCommandInfo", feature = "UnityEngine+InputSystem+LowLevel+IInputDeviceCommandInfo")]
    interface IInputDeviceCommandInfo, contract = IInputDeviceCommandInfo_Methods {
        methods {
            virtual(0) fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
