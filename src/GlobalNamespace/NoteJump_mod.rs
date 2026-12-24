use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteJump")]
cordl_type! {
    #[il2cpp("", "NoteJump", feature = "NoteJump")]
    class NoteJump: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _rotatedObject: __il::Gc<crate::UnityEngine::Transform>,
            pub _yAvoidanceUp: f32,
            pub _yAvoidanceDown: f32,
            pub _endDistanceOffset: f32,
            pub _playerTransforms: __il::Gc<crate::GlobalNamespace::PlayerTransforms>,
            pub _playerSpaceConvertor: __il::Gc<crate::GlobalNamespace::PlayerSpaceConvertor>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::IVariableMovementDataProvider>,
            pub noteJumpDidStartEvent: __il::Gc<crate::System::Action>,
            pub noteJumpDidFinishEvent: __il::Gc<crate::System::Action>,
            pub noteJumpDidPassMissedMarkerEvent: __il::Gc<crate::System::Action>,
            pub noteJumpDidPassThreeQuartersEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteJump>>>,
            pub noteJumpDidPassHalfEvent: __il::Gc<crate::System::Action>,
            pub noteJumpDidUpdateProgressEvent: __il::Gc<crate::System::Action_1<f32>>,
            pub _randomRotations: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub _localPosition: crate::UnityEngine::Vector3,
            pub _noteTime: f32,
            pub _yAvoidance: f32,
            pub _startRotation: crate::UnityEngine::Quaternion,
            pub _middleRotation: crate::UnityEngine::Quaternion,
            pub _endRotation: crate::UnityEngine::Quaternion,
            pub _startOffset: crate::UnityEngine::Vector3,
            pub _endOffset: crate::UnityEngine::Vector3,
            pub _gravityBase: f32,
            pub _halfJumpDuration: f32,
            pub _jumpDuration: f32,
            pub _gravity: f32,
            pub _startPos: crate::UnityEngine::Vector3,
            pub _endPos: crate::UnityEngine::Vector3,
            pub _missedTime: f32,
            pub _jumpStartedReported: bool,
            pub _missedMarkReported: bool,
            pub _threeQuartersMarkReported: bool,
            pub _halfJumpMarkReported: bool,
            pub _worldRotation: crate::UnityEngine::Quaternion,
            pub _inverseWorldRotation: crate::UnityEngine::Quaternion,
            pub _rotateTowardsPlayer: bool,
        }
        consts {
            kMissedTimeOffset: f32 = 0.15f32;
        }
        methods {
            inst fn Init(noteTime: f32, worldRotation: f32, moveEndOffset: crate::UnityEngine::Vector3, jumpEndOffset: crate::UnityEngine::Vector3, gravityBase: f32, flipYSide: f32, endRotation: f32, rotateTowardsPlayer: bool, useRandomRotation: bool);
            inst fn ManualUpdate() -> crate::UnityEngine::Vector3;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_noteJumpDidFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_noteJumpDidPassHalfEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_noteJumpDidPassMissedMarkerEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_noteJumpDidPassThreeQuartersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteJump>>>);
            inst fn add_noteJumpDidStartEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_noteJumpDidUpdateProgressEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn get_beatPos() -> crate::UnityEngine::Vector3;
            inst fn get_distanceToPlayer() -> f32;
            inst fn get_localPosition() -> crate::UnityEngine::Vector3;
            inst fn get_moveVec() -> crate::UnityEngine::Vector3;
            inst fn get_noteTime() -> f32;
            inst fn remove_noteJumpDidFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_noteJumpDidPassHalfEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_noteJumpDidPassMissedMarkerEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_noteJumpDidPassThreeQuartersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteJump>>>);
            inst fn remove_noteJumpDidStartEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_noteJumpDidUpdateProgressEvent(value: __il::Gc<crate::System::Action_1<f32>>);
        }
    }
}
