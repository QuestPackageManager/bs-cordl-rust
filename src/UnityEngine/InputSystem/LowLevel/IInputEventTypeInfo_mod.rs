use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+IInputEventTypeInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "IInputEventTypeInfo", feature = "UnityEngine+InputSystem+LowLevel+IInputEventTypeInfo")]
    interface IInputEventTypeInfo, contract = IInputEventTypeInfo_Methods {
        methods {
            virtual(0) fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
