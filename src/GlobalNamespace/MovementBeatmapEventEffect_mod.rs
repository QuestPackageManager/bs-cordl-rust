use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MovementBeatmapEventEffect")]
cordl_type! {
    #[il2cpp("", "MovementBeatmapEventEffect", feature = "MovementBeatmapEventEffect")]
    class MovementBeatmapEventEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _beatmapEventType: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _transitionSpeed: f32,
            pub _movementData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MovementBeatmapEventEffect_MovementData>>>,
            pub _transforms: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _currentMovementDataIdx: i32,
            pub _currentPositionOffset: crate::UnityEngine::Vector3,
            pub _prevPositionOffset: crate::UnityEngine::Vector3,
            pub _startLocalPositions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        types {
            #[cfg(feature = "MovementBeatmapEventEffect+MovementData")]
            pub MovementData = crate::GlobalNamespace::MovementBeatmapEventEffect_MovementData;
        }
        methods {
            inst fn FixedUpdate();
            inst fn HandleBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetLocalPositionOffsetsForAllObjects(localPositionOffset: crate::UnityEngine::Vector3);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MovementBeatmapEventEffect+MovementData")]
cordl_type! {
    #[il2cpp("", "MovementBeatmapEventEffect/MovementData", feature = "MovementBeatmapEventEffect+MovementData")]
    class MovementBeatmapEventEffect_MovementData: __il::Il2CppObject {
        fields {
            pub _localPositionOffset: crate::UnityEngine::Vector3,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_localPositionOffset() -> crate::UnityEngine::Vector3;
        }
    }
}
