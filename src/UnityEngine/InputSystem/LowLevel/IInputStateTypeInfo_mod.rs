use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+IInputStateTypeInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "IInputStateTypeInfo", feature = "UnityEngine+InputSystem+LowLevel+IInputStateTypeInfo")]
    interface IInputStateTypeInfo, contract = IInputStateTypeInfo_Methods {
        methods {
            virtual(0) fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
