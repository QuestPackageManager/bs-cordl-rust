use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberActivityCounter")]
cordl_type! {
    #[il2cpp("", "SaberActivityCounter", feature = "SaberActivityCounter")]
    class SaberActivityCounter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _averageWindowDuration: f32,
            pub _valuesPerSecond: f32,
            pub _increaseSpeed: f32,
            pub _decreaseSpeed: f32,
            pub _movementSensitivityThreshold: f32,
            pub _saberManager: __il::Gc<crate::GlobalNamespace::SaberManager>,
            pub _gamePause: __il::Gc<crate::GlobalNamespace::IGamePause>,
            pub totalDistanceDidChangeEvent: __il::Gc<crate::System::Action_1<f32>>,
            pub _prevLeftSaberTipPos: crate::UnityEngine::Vector3,
            pub _prevRightSaberTipPos: crate::UnityEngine::Vector3,
            pub _prevLeftHandPos: crate::UnityEngine::Vector3,
            pub _prevRightHandPos: crate::UnityEngine::Vector3,
            pub _hasPrevPos: bool,
            pub _leftSaberMovementDistance: f32,
            pub _rightSaberMovementDistance: f32,
            pub _leftHandMovementDistance: f32,
            pub _rightHandMovementDistance: f32,
            pub _saberMovementHistoryRecorder: __il::Gc<crate::GlobalNamespace::MovementHistoryRecorder>,
            pub _handMovementHistoryRecorder: __il::Gc<crate::GlobalNamespace::MovementHistoryRecorder>,
        }
        methods {
            inst fn Awake();
            inst fn HandleDidPauseEvent();
            inst fn HandleSaberPositionsWereUpdated(leftSaber: __il::Gc<crate::GlobalNamespace::Saber>, rightSaber: __il::Gc<crate::GlobalNamespace::Saber>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_totalDistanceDidChangeEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn get_handMovementAveragingValueRecorder() -> __il::Gc<crate::GlobalNamespace::AveragingValueRecorder>;
            inst fn get_leftHandMovementDistance() -> f32;
            inst fn get_leftSaberMovementDistance() -> f32;
            inst fn get_rightHandMovementDistance() -> f32;
            inst fn get_rightSaberMovementDistance() -> f32;
            inst fn get_saberMovementAveragingValueRecorder() -> __il::Gc<crate::GlobalNamespace::AveragingValueRecorder>;
            inst fn remove_totalDistanceDidChangeEvent(value: __il::Gc<crate::System::Action_1<f32>>);
        }
    }
}
