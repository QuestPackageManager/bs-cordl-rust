use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SharedInstanceHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SharedInstanceHandle", feature = "UnityEngine+Rendering+SharedInstanceHandle")]
    struct SharedInstanceHandle {
        implements {
            crate::System::IComparable_1<crate::UnityEngine::Rendering::SharedInstanceHandle>,
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::SharedInstanceHandle>,
        }
        fields {
            pub _index_k__BackingField: i32,
        }
        methods {
            inst fn CompareTo(other: crate::UnityEngine::Rendering::SharedInstanceHandle) -> i32;
            inst fn Equals(other: crate::UnityEngine::Rendering::SharedInstanceHandle) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_index() -> i32;
            inst fn get_valid() -> bool;
            inst fn set_index(value: i32);
        }
    }
}
