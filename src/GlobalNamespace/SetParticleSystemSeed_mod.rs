use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SetParticleSystemSeed")]
cordl_type! {
    #[il2cpp("", "SetParticleSystemSeed", feature = "SetParticleSystemSeed")]
    class SetParticleSystemSeed: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _determinismConfig: __il::Gc<crate::GlobalNamespace::DeterminismConfig>,
            pub _particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _useRandom: bool,
            pub _seed: u32,
        }
        methods {
            inst fn ApplySeed();
            inst fn GetSeed() -> u32;
            inst fn HandleDeterminismSync(_cordl__: bool);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
