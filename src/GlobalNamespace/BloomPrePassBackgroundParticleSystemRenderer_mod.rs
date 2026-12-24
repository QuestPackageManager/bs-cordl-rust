use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassBackgroundParticleSystemRenderer")]
cordl_type! {
    #[il2cpp("", "BloomPrePassBackgroundParticleSystemRenderer", feature = "BloomPrePassBackgroundParticleSystemRenderer")]
    class BloomPrePassBackgroundParticleSystemRenderer: crate::GlobalNamespace::BloomPrePassBackgroundNonLightRendererCore, marker = UnityObject {
        fields {
            pub _particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _renderer: __il::Gc<crate::UnityEngine::Renderer>,
        }
        methods {
            virtual(10) fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_renderer() -> __il::Gc<crate::UnityEngine::Renderer>;
        }
    }
}
