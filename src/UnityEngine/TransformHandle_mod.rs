use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TransformHandle")]
cordl_type! {
    #[il2cpp("UnityEngine", "TransformHandle", feature = "UnityEngine+TransformHandle")]
    struct TransformHandle {
        implements {
            crate::System::IComparable_1<crate::UnityEngine::TransformHandle>,
            crate::System::IEquatable_1<crate::UnityEngine::TransformHandle>,
        }
        fields {
            pub pTransformData: crate::System::IntPtr,
            pub id: crate::UnityEngine::EntityId,
        }
        methods {
            inst fn CompareTo(other: crate::UnityEngine::TransformHandle) -> i32;
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TransformHandle1(other: crate::UnityEngine::TransformHandle) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
        }
    }
}
