use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteController")]
cordl_type! {
    #[il2cpp("", "NoteController", feature = "NoteController")]
    class NoteController: crate::GlobalNamespace::NoteControllerBase, contract = NoteController_Methods, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IBeatmapObjectController,
            crate::GlobalNamespace::INoteMirrorable,
        }
        fields {
            pub _noteMovement: __il::Gc<crate::GlobalNamespace::NoteMovement>,
            pub _noteTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _hidden_k__BackingField: bool,
            pub _didInitEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerDidInitEvent>>>,
            pub _noteDidStartJumpEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidStartJumpEvent>>>,
            pub _noteDidFinishJumpEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidFinishJumpEvent>>>,
            pub _noteDidPassJumpThreeQuartersEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidPassJumpThreeQuartersEvent>>>,
            pub _noteWasCutEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteWasCutEvent>>>,
            pub _noteWasMissedEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteWasMissedEvent>>>,
            pub _noteDidStartDissolvingEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidStartDissolvingEvent>>>,
            pub _noteDidDissolveEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidDissolveEvent>>>,
            pub _noteData: __il::Gc<crate::GlobalNamespace::NoteData>,
            pub _dissolving: bool,
            pub _uniformScale: f32,
        }
        methods {
            virtual(14) fn Awake();
            inst fn Dissolve(duration: f32);
            inst fn DissolveCoroutine(duration: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn HandleNoteDidFinishJump();
            inst fn HandleNoteDidPassJumpThreeQuarters(noteMovement: __il::Gc<crate::GlobalNamespace::NoteMovement>);
            inst fn HandleNoteDidPassMissedMarkerEvent();
            inst fn HandleNoteDidStartJump();
            abstract(22) fn HiddenStateDidChange(hidden: bool);
            inst fn Hide(hide: bool);
            inst fn Init(noteData: __il::Gc<crate::GlobalNamespace::NoteData>, noteSpawnData: __il::ByRef<crate::GlobalNamespace::NoteSpawnData>, endRotation: f32, uniformScale: f32, rotateTowardsPlayer: bool, useRandomRotation: bool);
            virtual(16) fn ManualUpdate();
            ctor fn New();
            virtual(18) fn NoteDidFinishJump();
            virtual(19) fn NoteDidPassJumpThreeQuarters(noteMovement: __il::Gc<crate::GlobalNamespace::NoteMovement>);
            virtual(20) fn NoteDidPassMissedMarker();
            virtual(21) fn NoteDidStartDissolving();
            virtual(17) fn NoteDidStartJump();
            virtual(15) fn OnDestroy();
            abstract(23) fn Pause(pause: bool);
            inst fn SendNoteWasCutEvent(noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            inst fn SendNoteWasMissedEvent();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_beatPos() -> crate::UnityEngine::Vector3;
            virtual(4) fn get_didInitEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerDidInitEvent>>>;
            inst fn get_dissolving() -> bool;
            inst fn get_hidden() -> bool;
            inst fn get_inverseWorldRotation() -> crate::UnityEngine::Quaternion;
            inst fn get_jumpStartPos() -> crate::UnityEngine::Vector3;
            inst fn get_moveVec() -> crate::UnityEngine::Vector3;
            virtual(7) fn get_noteData() -> __il::Gc<crate::GlobalNamespace::NoteData>;
            inst fn get_noteDidDissolveEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidDissolveEvent>>>;
            inst fn get_noteDidFinishJumpEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidFinishJumpEvent>>>;
            virtual(5) fn get_noteDidPassJumpThreeQuartersEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidPassJumpThreeQuartersEvent>>>;
            virtual(6) fn get_noteDidStartDissolvingEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidStartDissolvingEvent>>>;
            inst fn get_noteDidStartJumpEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidStartJumpEvent>>>;
            inst fn get_noteTime() -> f32;
            inst fn get_noteTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_noteWasCutEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteWasCutEvent>>>;
            inst fn get_noteWasMissedEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteWasMissedEvent>>>;
            inst fn get_uniformScale() -> f32;
            inst fn get_worldRotation() -> crate::UnityEngine::Quaternion;
            inst fn set_hidden(value: bool);
        }
    }
}
