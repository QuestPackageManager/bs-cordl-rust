use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ContinuousFireEffect")]
cordl_type! {
    #[il2cpp("", "ContinuousFireEffect", feature = "ContinuousFireEffect")]
    class ContinuousFireEffect: crate::GlobalNamespace::FireEffect {
        fields {
            pub _fadeInDuration: f32,
            pub _fadeOutDuration: f32,
            pub _sustainDuration: f32,
            pub _flipbookSustainCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _bloomSustainCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _fadeInEndTime: f32,
            pub _fadeOutStartTime: f32,
            pub _effectStartTime: f32,
            pub _effectEndTime: f32,
            pub _lastSustainProgress: f32,
            pub _lastFadeOutProgress: f32,
        }
        methods {
            inst fn EndEffect();
            virtual(6) fn HandleColorChangeBeatmapEvent(e: __il::Gc<crate::GlobalNamespace::LightColorBeatmapEventData>);
            ctor fn New();
            inst fn SetInitialValues();
            virtual(4) fn Start();
            inst fn StartEffect(startTime: f32, endTime: f32);
            inst fn Update();
            inst fn UpdateEffect();
            inst fn UpdateRenderers(flipBookAlpha: f32, bloomAlpha: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
