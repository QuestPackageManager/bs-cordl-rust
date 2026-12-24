use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ParticleSystemContinuousEventEffect")]
cordl_type! {
    #[il2cpp("", "ParticleSystemContinuousEventEffect", feature = "ParticleSystemContinuousEventEffect")]
    class ParticleSystemContinuousEventEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _beatmapEvent: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _particleSystems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ParticleSystem>>>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        methods {
            inst fn HandleBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn ToggleEmitting(shouldPlay: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
