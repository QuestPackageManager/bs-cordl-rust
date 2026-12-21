use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrFuturePollResultEXT")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrFuturePollResultEXT", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrFuturePollResultEXT")]
    struct XrFuturePollResultEXT {
        fields {
            pub _type_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType,
            pub _next_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _state_k__BackingField: crate::UnityEngine::XR::OpenXR::NativeTypes::XrFutureStateEXT,
        }
        methods {
            inst fn _ctor_Il2CppObject_XrFutureStateEXT0(next: __il::Gc<__il::Il2CppObject>, state: crate::UnityEngine::XR::OpenXR::NativeTypes::XrFutureStateEXT) = ".ctor";
            inst fn _ctor_XrFutureStateEXT1(state: crate::UnityEngine::XR::OpenXR::NativeTypes::XrFutureStateEXT) = ".ctor";
            static fn get_defaultValue() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrFuturePollResultEXT;
            inst fn get_next() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_state() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrFutureStateEXT;
            inst fn get_type() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType;
            inst fn set_next(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_state(value: crate::UnityEngine::XR::OpenXR::NativeTypes::XrFutureStateEXT);
        }
    }
}
