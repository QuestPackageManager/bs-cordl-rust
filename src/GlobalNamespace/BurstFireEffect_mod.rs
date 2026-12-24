use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BurstFireEffect")]
cordl_type! {
    #[il2cpp("", "BurstFireEffect", feature = "BurstFireEffect")]
    class BurstFireEffect: crate::GlobalNamespace::FireEffect, marker = UnityObject {
        fields {
            pub _fadeOutDuration: f32,
            pub _flipbookFadeOutCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _bloomFadeOutCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _songTimeTweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>,
            pub _environmentContext: crate::GlobalNamespace::EnvironmentContext,
            pub _fadeOutTween: __il::Gc<crate::Tweening::FloatTween>,
        }
        methods {
            inst fn Awake();
            inst fn EndEffect();
            virtual(6) fn HandleColorChangeBeatmapEvent(e: __il::Gc<crate::GlobalNamespace::LightColorBeatmapEventData>);
            ctor fn New();
            virtual(5) fn OnDestroy();
            inst fn SetInitialValues();
            virtual(4) fn Start();
            inst fn StartEffect(_cordl_time: f32);
            inst fn UpdateFadeOutProgress(fadeOutProgress: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
