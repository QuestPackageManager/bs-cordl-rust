use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ParticleSystemLightWithIds")]
cordl_type! {
    #[il2cpp("", "ParticleSystemLightWithIds", feature = "ParticleSystemLightWithIds")]
    class ParticleSystemLightWithIds: crate::GlobalNamespace::RuntimeLightWithIds, marker = UnityObject {
        fields {
            pub _particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _setOnlyOnce: bool,
            pub _setColorOnly: bool,
            pub _minAlpha: f32,
            pub _mainModule: crate::UnityEngine::ParticleSystem_MainModule,
            pub _particles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ParticleSystem_Particle>>,
        }
        methods {
            virtual(4) fn Awake();
            virtual(8) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
