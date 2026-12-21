use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+MeshId")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "MeshId", feature = "UnityEngine+XR+MeshId")]
    struct MeshId {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::MeshId>,
        }
        fields {
            pub m_SubId1: u64,
            pub m_SubId2: u64,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_MeshId1(other: crate::UnityEngine::XR::MeshId) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
