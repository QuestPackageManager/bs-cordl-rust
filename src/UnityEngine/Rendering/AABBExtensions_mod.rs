use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AABBExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "AABBExtensions", feature = "UnityEngine+Rendering+AABBExtensions")]
    class AABBExtensions: __il::Il2CppObject {
        methods {
            static fn ToAABB(bounds: crate::UnityEngine::Bounds) -> crate::UnityEngine::Rendering::AABB;
            static fn ToBounds(aabb: crate::UnityEngine::Rendering::AABB) -> crate::UnityEngine::Bounds;
        }
    }
}
