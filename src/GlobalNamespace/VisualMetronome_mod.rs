use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VisualMetronome")]
cordl_type! {
    #[il2cpp("", "VisualMetronome", feature = "VisualMetronome")]
    class VisualMetronome: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _leftPadding: f32,
            pub _rightPadding: f32,
            pub _ticker: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _movingTicker: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _tickerImage: __il::Gc<crate::UnityEngine::UI::Graphic>,
            pub _movingTickerImage: __il::Gc<crate::UnityEngine::UI::Graphic>,
            pub _metronomeInterval: f32,
            pub _normalTickerSize: crate::UnityEngine::Vector2,
            pub _tickTickerSize0: crate::UnityEngine::Vector2,
            pub _tickTickerSize1: crate::UnityEngine::Vector2,
            pub _smooth: f32,
            pub _prevAudioTime: f32,
            pub _zeroOffset: f32,
            pub _direction: f32,
            pub _dontTickThisFrame: bool,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn SetMovingTickerNormalizedPosition(t: f32);
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_zeroOffset() -> f32;
            inst fn set_zeroOffset(value: f32);
        }
    }
}
