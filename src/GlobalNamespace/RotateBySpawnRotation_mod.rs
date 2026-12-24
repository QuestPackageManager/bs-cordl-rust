use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RotateBySpawnRotation")]
cordl_type! {
    #[il2cpp("", "RotateBySpawnRotation", feature = "RotateBySpawnRotation")]
    class RotateBySpawnRotation: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _aheadTime: f32,
            pub _smooth: f32,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _currentRotation: f32,
            pub _prevRotation: f32,
            pub _targetRotation: f32,
        }
        methods {
            inst fn FixedUpdate();
            inst fn HandleSpawnRotationBeatmapEvent(data: __il::Gc<crate::GlobalNamespace::BeatmapObjectData>);
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
