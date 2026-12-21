use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchMeshID")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchMeshID", feature = "UnityEngine+Rendering+BatchMeshID")]
    struct BatchMeshID {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::BatchMeshID>,
        }
        fields {
            pub value: u32,
        }
        methods {
            inst fn Equals_BatchMeshID1(other: crate::UnityEngine::Rendering::BatchMeshID) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn op_Equality(a: crate::UnityEngine::Rendering::BatchMeshID, b: crate::UnityEngine::Rendering::BatchMeshID) -> bool;
        }
    }
}
