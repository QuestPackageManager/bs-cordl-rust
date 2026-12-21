use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Input+HapticControl")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Input", "HapticControl", feature = "UnityEngine+XR+OpenXR+Input+HapticControl")]
    class HapticControl: crate::UnityEngine::InputSystem::InputControl_1<crate::UnityEngine::XR::OpenXR::Input::Haptic> {
        methods {
            ctor fn New();
            virtual(17) fn ReadUnprocessedValueFromState(statePtr: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::XR::OpenXR::Input::Haptic;
            inst fn _ctor() = ".ctor";
        }
    }
}
