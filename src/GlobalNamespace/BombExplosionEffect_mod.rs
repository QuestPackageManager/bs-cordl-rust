use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BombExplosionEffect")]
cordl_type! {
    #[il2cpp("", "BombExplosionEffect", feature = "BombExplosionEffect")]
    class BombExplosionEffect: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _debrisPS: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _explosionPS: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _debrisCount: i32,
            pub _explosionParticlesCount: i32,
            pub _emitParams: crate::UnityEngine::ParticleSystem_EmitParams,
            pub _explosionPSEmitParams: crate::UnityEngine::ParticleSystem_EmitParams,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn SpawnExplosion(pos: crate::UnityEngine::Vector3);
            inst fn SpawnExplosionWithOffset(pos: crate::UnityEngine::Vector3);
            inst fn _ctor() = ".ctor";
        }
    }
}
