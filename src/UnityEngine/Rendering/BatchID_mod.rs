use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchID")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchID", feature = "UnityEngine+Rendering+BatchID")]
    struct BatchID {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::BatchID>,
        }
        fields {
            pub value: u32,
        }
        methods {
            inst fn Equals_BatchID1(other: crate::UnityEngine::Rendering::BatchID) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
        }
    }
}
