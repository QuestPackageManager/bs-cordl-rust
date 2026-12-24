use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightPairSinMoveEventEffect")]
cordl_type! {
    #[il2cpp("", "LightPairSinMoveEventEffect", feature = "LightPairSinMoveEventEffect")]
    class LightPairSinMoveEventEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _eventL: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _eventR: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _switchOverrideRandomValuesEvent: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _overrideRandomValues: bool,
            pub _startValueOffset: f32,
            pub _startPositionOffset: crate::UnityEngine::Vector3,
            pub _endPositionOffset: crate::UnityEngine::Vector3,
            pub _transformL: __il::Gc<crate::UnityEngine::Transform>,
            pub _transformR: __il::Gc<crate::UnityEngine::Transform>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _random: __il::Gc<crate::GlobalNamespace::IRandom>,
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _movementDataL: __il::Gc<crate::GlobalNamespace::LightPairSinMoveEventEffect_MovementData>,
            pub _movementDataR: __il::Gc<crate::GlobalNamespace::LightPairSinMoveEventEffect_MovementData>,
            pub _randomGenerationFrameNum: i32,
            pub _randomStartOffset: f32,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        consts {
            kSpeedMultiplier: f32 = 1f32;
        }
        types {
            #[cfg(feature = "LightPairSinMoveEventEffect+MovementData")]
            pub MovementData = crate::GlobalNamespace::LightPairSinMoveEventEffect_MovementData;
        }
        methods {
            inst fn HandleBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn UpdateMovementData(beatmapEventDataValue: i32, movementData: __il::Gc<crate::GlobalNamespace::LightPairSinMoveEventEffect_MovementData>, movementValueOffset: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LightPairSinMoveEventEffect+MovementData")]
cordl_type! {
    #[il2cpp("", "LightPairSinMoveEventEffect/MovementData", feature = "LightPairSinMoveEventEffect+MovementData")]
    class LightPairSinMoveEventEffect_MovementData: __il::Il2CppObject {
        fields {
            pub enabled: bool,
            pub speed: f32,
            pub startPosition: crate::UnityEngine::Vector3,
            pub transform: __il::Gc<crate::UnityEngine::Transform>,
            pub startMovementValue: f32,
            pub movementValue: f32,
            pub side: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
