use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberClashEffect")]
cordl_type! {
    #[il2cpp("", "SaberClashEffect", feature = "SaberClashEffect")]
    class SaberClashEffect: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _sparkleParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _glowParticleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _rumblePreset: __il::Gc<crate::Libraries::HM::HMLib::VR::HapticPresetSO>,
            pub _saberClashChecker: __il::Gc<crate::GlobalNamespace::SaberClashChecker>,
            pub _hapticFeedbackController: __il::Gc<crate::GlobalNamespace::HapticFeedbackManager>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _sparkleParticleSystemEmmisionModule: crate::UnityEngine::ParticleSystem_EmissionModule,
            pub _glowParticleSystemEmmisionModule: crate::UnityEngine::ParticleSystem_EmissionModule,
            pub _sabersAreClashing: bool,
        }
        methods {
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDisable();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
