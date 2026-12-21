use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRApiVersion")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRApiVersion", feature = "UnityEngine+XR+OpenXR+OpenXRApiVersion")]
    class OpenXRApiVersion: __il::Il2CppObject {
        implements {
            crate::System::IComparable_1<__il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>>,
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>>,
        }
        fields {
            pub m_major: u16,
            pub m_minor: u16,
            pub m_patch: u32,
        }
        methods {
            inst fn CompareTo(other: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>) -> i32;
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OpenXRApiVersion1(other: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(major: u16, minor: u16, patch: u32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryParse(customRuntimeLoaderVersion: __il::Gc<__il::Il2CppString>, version: __il::ByRefMut<__il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>>) -> bool;
            inst fn _ctor(major: u16, minor: u16, patch: u32) = ".ctor";
            static fn get_Current() -> __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>;
            inst fn get_Major() -> u16;
            inst fn get_Minor() -> u16;
            inst fn get_Patch() -> u32;
            static fn op_Equality(lhs: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>, rhs: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>) -> bool;
            static fn op_GreaterThan(lhs: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>, rhs: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>) -> bool;
            static fn op_GreaterThanOrEqual(lhs: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>, rhs: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>) -> bool;
            static fn op_Inequality(lhs: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>, rhs: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>) -> bool;
            static fn op_LessThan(lhs: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>, rhs: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>) -> bool;
            static fn op_LessThanOrEqual(lhs: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>, rhs: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRApiVersion>) -> bool;
        }
    }
}
