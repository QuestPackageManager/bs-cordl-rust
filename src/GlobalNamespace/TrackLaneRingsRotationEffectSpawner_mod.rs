use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TrackLaneRingsRotationEffectSpawner")]
cordl_type! {
    #[il2cpp("", "TrackLaneRingsRotationEffectSpawner", feature = "TrackLaneRingsRotationEffectSpawner")]
    class TrackLaneRingsRotationEffectSpawner: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _trackLaneRingsRotationEffect: __il::Gc<crate::GlobalNamespace::TrackLaneRingsRotationEffect>,
            pub _beatmapEventType: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _rotation: f32,
            pub _rotationStep: f32,
            pub _rotationStepType: crate::GlobalNamespace::TrackLaneRingsRotationEffectSpawner_RotationStepType,
            pub _rotationPropagationSpeed: i32,
            pub _rotationFlexySpeed: f32,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _random: __il::Gc<crate::GlobalNamespace::IRandom>,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        types {
            #[cfg(feature = "TrackLaneRingsRotationEffectSpawner+RotationStepType")]
            pub RotationStepType = crate::GlobalNamespace::TrackLaneRingsRotationEffectSpawner_RotationStepType;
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
#[cfg(feature = "cordl_class_TrackLaneRingsRotationEffectSpawner+RotationStepType")]
cordl_type! {
    #[il2cpp("", "TrackLaneRingsRotationEffectSpawner/RotationStepType")]
    enum TrackLaneRingsRotationEffectSpawner_RotationStepType: i32 {
        MaxOr0 = 2i32,
        Range = 1i32,
        Range0ToMax = 0i32,
    }
}
