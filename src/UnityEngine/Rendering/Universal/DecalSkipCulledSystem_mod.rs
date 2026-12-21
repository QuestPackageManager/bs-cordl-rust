use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalSkipCulledSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalSkipCulledSystem", feature = "UnityEngine+Rendering+Universal+DecalSkipCulledSystem")]
    class DecalSkipCulledSystem: __il::Il2CppObject {
        fields {
            pub m_EntityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>,
            pub m_Sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_Camera: __il::Gc<crate::UnityEngine::Camera>,
        }
        methods {
            inst fn Execute_Camera0(camera: __il::Gc<crate::UnityEngine::Camera>) = "Execute";
            inst fn Execute_DecalCulledChunk_i32_1(culledChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCulledChunk>, count: i32) = "Execute";
            static fn GetSceneCullingMaskFromCamera(camera: __il::Gc<crate::UnityEngine::Camera>) -> u64;
            ctor fn New(entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>);
            inst fn _ctor(entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>) = ".ctor";
        }
    }
}
