use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalDrawErrorSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalDrawErrorSystem", feature = "UnityEngine+Rendering+Universal+DecalDrawErrorSystem")]
    class DecalDrawErrorSystem: crate::UnityEngine::Rendering::Universal::DecalDrawSystem {
        fields {
            pub m_Technique: crate::UnityEngine::Rendering::Universal::DecalTechnique,
        }
        methods {
            virtual(4) fn GetMaterial(decalEntityChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityChunk>) -> __il::Gc<crate::UnityEngine::Material>;
            virtual(5) fn GetPassIndex(decalCachedChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCachedChunk>) -> i32;
            ctor fn New(entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>, technique: crate::UnityEngine::Rendering::Universal::DecalTechnique);
            inst fn _ctor(entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>, technique: crate::UnityEngine::Rendering::Universal::DecalTechnique) = ".ctor";
        }
    }
}
