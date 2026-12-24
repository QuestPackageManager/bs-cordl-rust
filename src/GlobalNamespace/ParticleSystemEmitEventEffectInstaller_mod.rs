use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ParticleSystemEmitEventEffectInstaller")]
cordl_type! {
    #[il2cpp("", "ParticleSystemEmitEventEffectInstaller", feature = "ParticleSystemEmitEventEffectInstaller")]
    class ParticleSystemEmitEventEffectInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        fields {
            pub _particleSystemEventControllerPrefab: __il::Gc<crate::GlobalNamespace::ParticleSystemEventController>,
            pub _particleSystemEventControllerInitialSize: i32,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
