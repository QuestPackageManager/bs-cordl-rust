use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VariableMovementDataProvider")]
cordl_type! {
    #[il2cpp("", "VariableMovementDataProvider", feature = "VariableMovementDataProvider")]
    class VariableMovementDataProvider: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IVariableMovementDataProvider,
            crate::System::IDisposable,
        }
        fields {
            pub _wasUpdatedThisFrame_k__BackingField: bool,
            pub _playerTransforms: __il::Gc<crate::GlobalNamespace::PlayerTransforms>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _njsDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _targetNoteJumpMovementSpeed: f32,
            pub _noteJumpMovementSpeed: f32,
            pub _prevNoteJumpMovementSpeed: f32,
            pub _jumpDistance: f32,
            pub _halfJumpDistance: f32,
            pub _jumpDuration: f32,
            pub _halfJumpDuration: f32,
            pub _waitingDuration: f32,
            pub _moveStartPosition: crate::UnityEngine::Vector3,
            pub _moveEndPosition: crate::UnityEngine::Vector3,
            pub _jumpEndPosition: crate::UnityEngine::Vector3,
            pub _noteJumpValueType: crate::GlobalNamespace::BeatmapObjectSpawnMovementData_NoteJumpValueType,
            pub _halfJumpDurationInBeats: f32,
            pub _initOneBeatDuration: f32,
            pub _initNoteJumpMovementSpeed: f32,
            pub _spawnAheadTime: f32,
            pub _centerPosition: crate::UnityEngine::Vector3,
            pub _forwardVector: crate::UnityEngine::Vector3,
            pub _relativeNoteJumpSpeedInterpolation: crate::GlobalNamespace::VariableMovementDataProvider_InterpolationData,
        }
        consts {
            kInitMoveSpeed: f32 = 200f32;
            kMinNoteJumpMovementSpeed: f32 = 0.01f32;
            kMoveDistance: f32 = 100f32;
            kMoveDuration: f32 = 0.5f32;
        }
        types {
            #[cfg(feature = "VariableMovementDataProvider+InterpolationData")]
            pub InterpolationData = crate::GlobalNamespace::VariableMovementDataProvider_InterpolationData;
        }
        methods {
            inst fn CalculateCurrentNoteJumpGravity(gravityBase: f32) -> f32;
            inst fn Dispose();
            inst fn HandleNoteJumpMovementSpeedEvent(currentEventData: __il::Gc<crate::GlobalNamespace::NoteJumpSpeedEventData>);
            inst fn Init(startHalfJumpDurationInBeats: f32, maxHalfJumpDistance: f32, noteJumpMovementSpeed: f32, minRelativeNoteJumpSpeed: f32, bpm: f32, noteJumpValueType: crate::GlobalNamespace::BeatmapObjectSpawnMovementData_NoteJumpValueType, noteJumpValue: f32, centerPosition: crate::UnityEngine::Vector3, forwardVector: crate::UnityEngine::Vector3);
            inst fn JumpPosYForLineLayerAtDistanceFromPlayerWithoutJumpOffset(highestJumpPosY: f32, distanceFromPlayer: f32) -> f32;
            inst fn ManualUpdate(songTime: f32);
            ctor fn New(playerTransforms: __il::Gc<crate::GlobalNamespace::PlayerTransforms>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
            inst fn NoteJumpGravityForLineLayerWithoutJumpOffset(highestJumpPosY: f32, beforeJumpLineLayer: crate::GlobalNamespace::NoteLineLayer) -> f32;
            inst fn _ctor(playerTransforms: __il::Gc<crate::GlobalNamespace::PlayerTransforms>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>) = ".ctor";
            inst fn get_halfJumpDuration() -> f32;
            inst fn get_jumpDistance() -> f32;
            inst fn get_jumpDuration() -> f32;
            inst fn get_jumpEndPosition() -> crate::UnityEngine::Vector3;
            inst fn get_moveDuration() -> f32;
            inst fn get_moveEndPosition() -> crate::UnityEngine::Vector3;
            inst fn get_moveStartPosition() -> crate::UnityEngine::Vector3;
            inst fn get_noteJumpSpeed() -> f32;
            inst fn get_spawnAheadTime() -> f32;
            inst fn get_targetNoteJumpSpeed() -> f32;
            inst fn get_waitingDuration() -> f32;
            inst fn get_wasUpdatedThisFrame() -> bool;
            inst fn set_wasUpdatedThisFrame(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_VariableMovementDataProvider+InterpolationData")]
cordl_type! {
    #[il2cpp("", "VariableMovementDataProvider/InterpolationData", feature = "VariableMovementDataProvider+InterpolationData")]
    struct VariableMovementDataProvider_InterpolationData {
        fields {
            pub _fromValue: f32,
            pub _toValue: f32,
            pub _fromTime: f32,
            pub _duration: f32,
            pub _easeType: crate::GlobalNamespace::EaseType,
        }
        methods {
            inst fn GetValue(_cordl_time: f32) -> f32;
            inst fn SetValues(fromValue: f32, toValue: f32, fromTime: f32, toTime: f32, easeType: crate::GlobalNamespace::EaseType);
        }
    }
}
