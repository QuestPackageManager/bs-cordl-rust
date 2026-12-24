use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ParticleSystemEventEffect")]
cordl_type! {
    #[il2cpp("", "ParticleSystemEventEffect", feature = "ParticleSystemEventEffect")]
    class ParticleSystemEventEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lightColor0: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _lightColor1: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _highlightColor0: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _highlightColor1: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _lightOnStart: bool,
            pub _colorEvent: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _particleSystem: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _lightIsOn: bool,
            pub _offColor: crate::UnityEngine::Color,
            pub _highlightValue: f32,
            pub _afterHighlightColor: crate::UnityEngine::Color,
            pub _highlightColor: crate::UnityEngine::Color,
            pub kFadeSpeed: f32,
            pub _mainModule: crate::UnityEngine::ParticleSystem_MainModule,
            pub _particles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ParticleSystem_Particle>>,
            pub _particleColor: crate::UnityEngine::Color,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        methods {
            inst fn HandleBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn RefreshParticles();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
