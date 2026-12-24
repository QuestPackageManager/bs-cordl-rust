use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ShockwaveEffect")]
cordl_type! {
    #[il2cpp("", "ShockwaveEffect", feature = "ShockwaveEffect")]
    class ShockwaveEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _shockwavePS: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _shockwavePSEmitParams: crate::UnityEngine::ParticleSystem_EmitParams,
            pub _prevShockwaveParticleSpawnTime: f32,
        }
        methods {
            ctor fn New();
            inst fn SpawnShockwave(pos: crate::UnityEngine::Vector3);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
