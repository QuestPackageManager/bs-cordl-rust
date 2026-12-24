use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightRotationEventEffect")]
cordl_type! {
    #[il2cpp("", "LightRotationEventEffect", feature = "LightRotationEventEffect")]
    class LightRotationEventEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _event: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _rotationVector: crate::UnityEngine::Vector3,
            pub _rotationSpeedMultiplier: f32,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _random: __il::Gc<crate::GlobalNamespace::IRandom>,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _startRotation: crate::UnityEngine::Quaternion,
            pub _rotationSpeed: f32,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        consts {
            kSpeedMultiplier: f32 = 20f32;
        }
        methods {
            inst fn HandleBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
