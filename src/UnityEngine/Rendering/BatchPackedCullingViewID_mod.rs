use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchPackedCullingViewID")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchPackedCullingViewID", feature = "UnityEngine+Rendering+BatchPackedCullingViewID")]
    struct BatchPackedCullingViewID {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::BatchPackedCullingViewID>,
        }
        fields {
            pub handle: u64,
        }
        methods {
            inst fn Equals_BatchPackedCullingViewID0(other: crate::UnityEngine::Rendering::BatchPackedCullingViewID) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetInstanceID() -> i32;
        }
    }
}
