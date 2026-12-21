use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+MeshCollider")]
cordl_type! {
    #[il2cpp("UnityEngine", "MeshCollider", feature = "UnityEngine+MeshCollider")]
    class MeshCollider: crate::UnityEngine::Collider {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_convex() -> bool;
            static fn get_convex_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_cookingOptions() -> crate::UnityEngine::MeshColliderCookingOptions;
            static fn get_cookingOptions_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::MeshColliderCookingOptions;
            inst fn get_inflateMesh() -> bool;
            inst fn get_sharedMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            static fn get_sharedMesh_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_skinWidth() -> f32;
            inst fn get_smoothSphereCollisions() -> bool;
            inst fn set_convex(value: bool);
            static fn set_convex_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_cookingOptions(value: crate::UnityEngine::MeshColliderCookingOptions);
            static fn set_cookingOptions_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::MeshColliderCookingOptions);
            inst fn set_inflateMesh(value: bool);
            inst fn set_sharedMesh(value: __il::Gc<crate::UnityEngine::Mesh>);
            static fn set_sharedMesh_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_skinWidth(value: f32);
            inst fn set_smoothSphereCollisions(value: bool);
        }
    }
}
