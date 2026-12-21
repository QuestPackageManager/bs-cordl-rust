use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalDrawDBufferSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalDrawDBufferSystem", feature = "UnityEngine+Rendering+Universal+DecalDrawDBufferSystem")]
    class DecalDrawDBufferSystem: crate::UnityEngine::Rendering::Universal::DecalDrawSystem {
        methods {
            virtual(5) fn GetPassIndex(decalCachedChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCachedChunk>) -> i32;
            ctor fn New(entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>);
            inst fn _ctor(entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>) = ".ctor";
        }
    }
}
