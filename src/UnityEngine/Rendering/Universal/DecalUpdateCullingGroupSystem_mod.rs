use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalUpdateCullingGroupSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalUpdateCullingGroupSystem", feature = "UnityEngine+Rendering+Universal+DecalUpdateCullingGroupSystem")]
    class DecalUpdateCullingGroupSystem: __il::Il2CppObject {
        fields {
            pub m_BoundingDistance: __il::Gc<__il::Il2CppArray<f32>>,
            pub m_Camera: __il::Gc<crate::UnityEngine::Camera>,
            pub m_EntityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>,
            pub m_Sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
        }
        methods {
            inst fn Execute_Camera0(camera: __il::Gc<crate::UnityEngine::Camera>) = "Execute";
            inst fn Execute_DecalCachedChunk_DecalCulledChunk_i32_1(cachedChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCachedChunk>, culledChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCulledChunk>, count: i32) = "Execute";
            static fn GetSceneCullingMaskFromCamera(camera: __il::Gc<crate::UnityEngine::Camera>) -> u64;
            ctor fn New(entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>, drawDistance: f32);
            inst fn _ctor(entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>, drawDistance: f32) = ".ctor";
            inst fn get_boundingDistance() -> f32;
            inst fn set_boundingDistance(value: f32);
        }
    }
}
