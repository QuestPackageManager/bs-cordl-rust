use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DepthState")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DepthState", feature = "UnityEngine+Rendering+DepthState")]
    struct DepthState {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::DepthState>,
        }
        fields {
            pub m_WriteEnabled: u8,
            pub m_CompareFunction: i8,
        }
        methods {
            inst fn Equals_DepthState0(other: crate::UnityEngine::Rendering::DepthState) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(writeEnabled: bool, compareFunction: crate::UnityEngine::Rendering::CompareFunction) = ".ctor";
            inst fn get_compareFunction() -> crate::UnityEngine::Rendering::CompareFunction;
            static fn get_defaultValue() -> crate::UnityEngine::Rendering::DepthState;
        }
    }
}
