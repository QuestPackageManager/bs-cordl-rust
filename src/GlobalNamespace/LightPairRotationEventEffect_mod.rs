use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightPairRotationEventEffect")]
cordl_type! {
    #[il2cpp("", "LightPairRotationEventEffect", feature = "LightPairRotationEventEffect")]
    class LightPairRotationEventEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _eventL: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _eventR: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _switchOverrideRandomValuesEvent: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _rotationVector: crate::UnityEngine::Vector3,
            pub _overrideRandomValues: bool,
            pub _useZPositionForAngleOffset: bool,
            pub _zPositionAngleOffsetScale: f32,
            pub _startRotation: f32,
            pub _transformL: __il::Gc<crate::UnityEngine::Transform>,
            pub _transformR: __il::Gc<crate::UnityEngine::Transform>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _random: __il::Gc<crate::GlobalNamespace::IRandom>,
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _rotationDataL: __il::Gc<crate::GlobalNamespace::LightPairRotationEventEffect_RotationData>,
            pub _rotationDataR: __il::Gc<crate::GlobalNamespace::LightPairRotationEventEffect_RotationData>,
            pub _randomGenerationFrameNum: i32,
            pub _randomStartRotation: f32,
            pub _randomDirection: f32,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        consts {
            kSpeedMultiplier: f32 = 20f32;
        }
        types {
            #[cfg(feature = "LightPairRotationEventEffect+RotationData")]
            pub RotationData = crate::GlobalNamespace::LightPairRotationEventEffect_RotationData;
        }
        methods {
            inst fn HandleBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn UpdateRotationData(beatmapEventDataValue: i32, rotationData: __il::Gc<crate::GlobalNamespace::LightPairRotationEventEffect_RotationData>, startRotationOffset: f32, direction: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LightPairRotationEventEffect+RotationData")]
cordl_type! {
    #[il2cpp("", "LightPairRotationEventEffect/RotationData", feature = "LightPairRotationEventEffect+RotationData")]
    class LightPairRotationEventEffect_RotationData: __il::Il2CppObject {
        fields {
            pub enabled: bool,
            pub rotationSpeed: f32,
            pub startRotation: crate::UnityEngine::Quaternion,
            pub transform: __il::Gc<crate::UnityEngine::Transform>,
            pub startRotationAngle: f32,
            pub rotationAngle: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
