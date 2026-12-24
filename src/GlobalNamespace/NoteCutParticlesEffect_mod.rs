use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteCutParticlesEffect")]
cordl_type! {
    #[il2cpp("", "NoteCutParticlesEffect", feature = "NoteCutParticlesEffect")]
    class NoteCutParticlesEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _sparklesPS: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _explosionPS: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _explosionCorePS: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _explosionPrePassBloomPS: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _sparklesPSEmitParams: crate::UnityEngine::ParticleSystem_EmitParams,
            pub _sparklesPSMainModule: crate::UnityEngine::ParticleSystem_MainModule,
            pub _sparklesPSShapeModule: crate::UnityEngine::ParticleSystem_ShapeModule,
            pub _sparklesLifetimeMinMaxCurve: crate::UnityEngine::ParticleSystem_MinMaxCurve,
            pub _explosionPSEmitParams: crate::UnityEngine::ParticleSystem_EmitParams,
            pub _explosionCorePSEmitParams: crate::UnityEngine::ParticleSystem_EmitParams,
            pub _explosionCorePSMainModule: crate::UnityEngine::ParticleSystem_MainModule,
            pub _explosionCorePSShapeModule: crate::UnityEngine::ParticleSystem_ShapeModule,
            pub _explosionPrePassBloomPSShapeModule: crate::UnityEngine::ParticleSystem_ShapeModule,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn SpawnParticles(cutPoint: crate::UnityEngine::Vector3, cutNormal: crate::UnityEngine::Vector3, saberDir: crate::UnityEngine::Vector3, saberSpeed: f32, noteMovementVec: crate::UnityEngine::Vector3, color: crate::UnityEngine::Color32, sparkleParticlesCount: i32, explosionParticlesCount: i32, lifetimeMultiplier: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
