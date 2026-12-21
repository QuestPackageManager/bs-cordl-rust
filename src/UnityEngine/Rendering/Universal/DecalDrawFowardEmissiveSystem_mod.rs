use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalDrawFowardEmissiveSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalDrawFowardEmissiveSystem", feature = "UnityEngine+Rendering+Universal+DecalDrawFowardEmissiveSystem")]
    class DecalDrawFowardEmissiveSystem: crate::UnityEngine::Rendering::Universal::DecalDrawSystem {
        methods {
            virtual(5) fn GetPassIndex(decalCachedChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCachedChunk>) -> i32;
            ctor fn New(entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>);
            inst fn _ctor(entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>) = ".ctor";
        }
    }
}
