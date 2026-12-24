use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObstacleSaberSparkleEffect")]
cordl_type! {
    #[il2cpp("", "ObstacleSaberSparkleEffect", feature = "ObstacleSaberSparkleEffect")]
    class ObstacleSaberSparkleEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _sparkleParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _burnParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _sparkleParticleSystemEmissionModule: crate::UnityEngine::ParticleSystem_EmissionModule,
            pub _burnParticleSystemEmissionModule: crate::UnityEngine::ParticleSystem_EmissionModule,
        }
        methods {
            inst fn Awake();
            inst fn IsEmitting() -> bool;
            ctor fn New();
            inst fn SetPositionAndRotation(pos: crate::UnityEngine::Vector3, rot: crate::UnityEngine::Quaternion);
            inst fn StartEmission();
            inst fn StopEmission();
            inst fn _ctor() = ".ctor";
            inst fn set_color(value: crate::UnityEngine::Color);
        }
    }
}
