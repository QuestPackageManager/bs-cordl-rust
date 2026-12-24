use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ParticleSystemLightWithId")]
cordl_type! {
    #[il2cpp("", "ParticleSystemLightWithId", feature = "ParticleSystemLightWithId")]
    class ParticleSystemLightWithId: crate::GlobalNamespace::LightWithIdMonoBehaviour, marker = UnityObject {
        fields {
            pub _particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub setOnlyOnce: bool,
            pub _setColorOnly: bool,
            pub _intensity: f32,
            pub _minAlpha: f32,
            pub _mainModule: crate::UnityEngine::ParticleSystem_MainModule,
            pub _particles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ParticleSystem_Particle>>,
        }
        methods {
            inst fn Awake();
            virtual(11) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
        }
    }
}
