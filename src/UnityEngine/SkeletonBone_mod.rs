use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SkeletonBone")]
cordl_type! {
    #[il2cpp("UnityEngine", "SkeletonBone", feature = "UnityEngine+SkeletonBone")]
    struct SkeletonBone {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub parentName: __il::Gc<__il::Il2CppString>,
            pub position: crate::UnityEngine::Vector3,
            pub rotation: crate::UnityEngine::Quaternion,
            pub scale: crate::UnityEngine::Vector3,
        }
    }
}
