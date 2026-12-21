use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchMaterialID")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchMaterialID", feature = "UnityEngine+Rendering+BatchMaterialID")]
    struct BatchMaterialID {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::BatchMaterialID>,
        }
        fields {
            pub value: u32,
        }
        methods {
            inst fn Equals_BatchMaterialID1(other: crate::UnityEngine::Rendering::BatchMaterialID) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn op_Equality(a: crate::UnityEngine::Rendering::BatchMaterialID, b: crate::UnityEngine::Rendering::BatchMaterialID) -> bool;
        }
    }
}
