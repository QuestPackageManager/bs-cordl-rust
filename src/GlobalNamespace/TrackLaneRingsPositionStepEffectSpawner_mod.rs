use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TrackLaneRingsPositionStepEffectSpawner")]
cordl_type! {
    #[il2cpp("", "TrackLaneRingsPositionStepEffectSpawner", feature = "TrackLaneRingsPositionStepEffectSpawner")]
    class TrackLaneRingsPositionStepEffectSpawner: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _trackLaneRingsManager: __il::Gc<crate::GlobalNamespace::TrackLaneRingsManager>,
            pub _beatmapEventType: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _minPositionStep: f32,
            pub _maxPositionStep: f32,
            pub _moveSpeed: f32,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        methods {
            inst fn HandleBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
