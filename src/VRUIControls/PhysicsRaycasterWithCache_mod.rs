use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRUIControls+PhysicsRaycasterWithCache")]
cordl_type! {
    #[il2cpp("VRUIControls", "PhysicsRaycasterWithCache", feature = "VRUIControls+PhysicsRaycasterWithCache")]
    class PhysicsRaycasterWithCache: __il::Il2CppObject {
        fields {
            pub _cachedRaycasts: __il::Gc<crate::System::Collections::Generic::List_1<crate::VRUIControls::PhysicsRaycasterWithCache_CachedRaycast>>,
            pub _lastFrameCount: i32,
        }
        types {
            #[cfg(feature = "VRUIControls+PhysicsRaycasterWithCache+CachedRaycast")]
            pub CachedRaycast = crate::VRUIControls::PhysicsRaycasterWithCache_CachedRaycast;
        }
        methods {
            ctor fn New();
            inst fn Raycast(ray: crate::UnityEngine::Ray, hitInfo: __il::ByRefMut<crate::UnityEngine::RaycastHit>, maxDistance: f32, layerMask: i32) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_VRUIControls+PhysicsRaycasterWithCache+CachedRaycast")]
cordl_type! {
    #[il2cpp("VRUIControls", "PhysicsRaycasterWithCache/CachedRaycast", feature = "VRUIControls+PhysicsRaycasterWithCache+CachedRaycast")]
    struct PhysicsRaycasterWithCache_CachedRaycast {
        fields {
            pub wasHit: bool,
            pub ray: crate::UnityEngine::Ray,
            pub hitInfo: crate::UnityEngine::RaycastHit,
            pub maxDistance: f32,
            pub layerMask: i32,
        }
        methods {
            inst fn _ctor(wasHit: bool, ray: crate::UnityEngine::Ray, hitInfo: crate::UnityEngine::RaycastHit, maxDistance: f32, layerMask: i32) = ".ctor";
        }
    }
}
