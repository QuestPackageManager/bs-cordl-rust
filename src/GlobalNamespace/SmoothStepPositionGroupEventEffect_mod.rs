use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SmoothStepPositionGroupEventEffect")]
cordl_type! {
    #[il2cpp("", "SmoothStepPositionGroupEventEffect", feature = "SmoothStepPositionGroupEventEffect")]
    class SmoothStepPositionGroupEventEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _event: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _elements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _clampValue: bool,
            pub _eventValueMin: i32,
            pub _eventValueMax: i32,
            pub _baseOffset: crate::UnityEngine::Vector3,
            pub _movementVector: crate::UnityEngine::Vector3,
            pub _stepSize: f32,
            pub _easeType: crate::GlobalNamespace::EaseType,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>,
            pub _positionTween: __il::Gc<crate::Tweening::Vector3Tween>,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _startPos: crate::UnityEngine::Vector3,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        methods {
            inst fn Awake();
            inst fn GetPositionForValue(value: i32) -> crate::UnityEngine::Vector3;
            inst fn HandleBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetPosition(position: crate::UnityEngine::Vector3);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
