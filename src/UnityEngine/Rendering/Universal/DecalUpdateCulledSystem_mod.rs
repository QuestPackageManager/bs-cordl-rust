use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalUpdateCulledSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalUpdateCulledSystem", feature = "UnityEngine+Rendering+Universal+DecalUpdateCulledSystem")]
    class DecalUpdateCulledSystem: __il::Il2CppObject {
        fields {
            pub m_EntityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>,
            pub m_Sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
        }
        methods {
            inst fn Execute_0() = "Execute";
            inst fn Execute_DecalCulledChunk_i32_1(culledChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCulledChunk>, count: i32) = "Execute";
            ctor fn New(entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>);
            inst fn _ctor(entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>) = ".ctor";
        }
    }
}
