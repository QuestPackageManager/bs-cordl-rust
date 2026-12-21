use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUInstanceIndex")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUInstanceIndex", feature = "UnityEngine+Rendering+GPUInstanceIndex")]
    struct GPUInstanceIndex {
        implements {
            crate::System::IComparable_1<crate::UnityEngine::Rendering::GPUInstanceIndex>,
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::GPUInstanceIndex>,
        }
        fields {
            pub _index_k__BackingField: i32,
        }
        methods {
            inst fn CompareTo(other: crate::UnityEngine::Rendering::GPUInstanceIndex) -> i32;
            inst fn Equals(other: crate::UnityEngine::Rendering::GPUInstanceIndex) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_index() -> i32;
            inst fn get_valid() -> bool;
            inst fn set_index(value: i32);
        }
    }
}
