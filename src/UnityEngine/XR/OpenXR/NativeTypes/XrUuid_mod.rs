use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrUuid")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrUuid", feature = "UnityEngine+XR+OpenXR+NativeTypes+XrUuid")]
    struct XrUuid {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid>,
        }
        fields {
            pub _dataPart1_k__BackingField: u64,
            pub _dataPart2_k__BackingField: u64,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(dataPart1: u64, dataPart2: u64) = ".ctor";
            inst fn get_dataPart1() -> u64;
            inst fn get_dataPart2() -> u64;
            static fn get_empty() -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrUuid;
        }
    }
}
