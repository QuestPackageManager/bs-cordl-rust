use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteMovement")]
cordl_type! {
    #[il2cpp("", "NoteMovement", feature = "NoteMovement")]
    class NoteMovement: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _waiting: __il::Gc<crate::GlobalNamespace::NoteWaiting>,
            pub _floorMovement: __il::Gc<crate::GlobalNamespace::NoteFloorMovement>,
            pub _jump: __il::Gc<crate::GlobalNamespace::NoteJump>,
            pub _zOffset: f32,
            pub _variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::IVariableMovementDataProvider>,
            pub didInitEvent: __il::Gc<crate::System::Action>,
            pub noteDidStartJumpEvent: __il::Gc<crate::System::Action>,
            pub noteDidFinishJumpEvent: __il::Gc<crate::System::Action>,
            pub noteDidPassMissedMarkerEvent: __il::Gc<crate::System::Action>,
            pub noteDidPassHalfJumpEvent: __il::Gc<crate::System::Action>,
            pub noteDidPassJumpThreeQuartersEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteMovement>>>,
            pub noteDidMoveInJumpPhaseEvent: __il::Gc<crate::System::Action>,
            pub _position: crate::UnityEngine::Vector3,
            pub _prevPosition: crate::UnityEngine::Vector3,
            pub _localPosition: crate::UnityEngine::Vector3,
            pub _prevLocalPosition: crate::UnityEngine::Vector3,
            pub _distanceToPlayer: f32,
        }
        methods {
            inst fn Awake();
            inst fn HandleNoteJumpDidFinish();
            inst fn HandleNoteJumpDidPassMissedMark();
            inst fn HandleNoteJumpDidPassThreeQuarters(noteJump: __il::Gc<crate::GlobalNamespace::NoteJump>);
            inst fn HandleNoteJumpDidStart();
            inst fn HandleNoteJumpNoteJumpDidPassHalf();
            inst fn Init(noteTime: f32, worldRotation: f32, noteSpawnData: __il::ByRef<crate::GlobalNamespace::NoteSpawnData>, flipYSide: f32, endRotation: f32, rotateTowardsPlayer: bool, useRandomRotation: bool);
            inst fn ManualUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
            inst fn add_didInitEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_noteDidFinishJumpEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_noteDidMoveInJumpPhaseEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_noteDidPassHalfJumpEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_noteDidPassJumpThreeQuartersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteMovement>>>);
            inst fn add_noteDidPassMissedMarkerEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_noteDidStartJumpEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_beatPos() -> crate::UnityEngine::Vector3;
            inst fn get_distanceToPlayer() -> f32;
            inst fn get_inverseWorldRotation() -> crate::UnityEngine::Quaternion;
            inst fn get_jumpMoveVec() -> crate::UnityEngine::Vector3;
            inst fn get_localPosition() -> crate::UnityEngine::Vector3;
            inst fn get_moveEndPos() -> crate::UnityEngine::Vector3;
            inst fn get_noteTime() -> f32;
            inst fn get_position() -> crate::UnityEngine::Vector3;
            inst fn get_prevLocalPosition() -> crate::UnityEngine::Vector3;
            inst fn get_prevPosition() -> crate::UnityEngine::Vector3;
            inst fn get_worldRotation() -> crate::UnityEngine::Quaternion;
            inst fn remove_didInitEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_noteDidFinishJumpEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_noteDidMoveInJumpPhaseEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_noteDidPassHalfJumpEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_noteDidPassJumpThreeQuartersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteMovement>>>);
            inst fn remove_noteDidPassMissedMarkerEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_noteDidStartJumpEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
