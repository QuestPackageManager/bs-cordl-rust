use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MirroredNoteController_1")]
cordl_type! {
    #[il2cpp("", "MirroredNoteController`1", feature = "MirroredNoteController_1")]
    class MirroredNoteController_1<T>: crate::GlobalNamespace::NoteControllerBase, contract = MirroredNoteController_1_Methods, marker = UnityObject {
        implements {
            crate::GlobalNamespace::INoteControllerNoteDidPassJumpThreeQuartersEvent,
            crate::GlobalNamespace::INoteControllerNoteDidStartDissolvingEvent,
        }
        fields {
            pub _noteTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub followedNote: T,
            pub _followedNoteTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _didInitEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerDidInitEvent>>>,
            pub _noteDidPassJumpThreeQuartersEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidPassJumpThreeQuartersEvent>>>,
            pub _noteDidStartDissolvingEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidStartDissolvingEvent>>>,
        }
        methods {
            inst fn HandleNoteControllerNoteDidPassJumpThreeQuarters(noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>);
            inst fn HandleNoteControllerNoteDidStartDissolving(noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>, duration: f32);
            inst fn Hide(hide: bool);
            virtual(10) fn Mirror(noteController: T);
            ctor fn New();
            inst fn OnDestroy();
            inst fn RemoveListeners();
            inst fn Update();
            inst fn UpdatePositionAndRotation();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_didInitEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerDidInitEvent>>>;
            virtual(7) fn get_noteData() -> __il::Gc<crate::GlobalNamespace::NoteData>;
            virtual(5) fn get_noteDidPassJumpThreeQuartersEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidPassJumpThreeQuartersEvent>>>;
            virtual(6) fn get_noteDidStartDissolvingEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidStartDissolvingEvent>>>;
        }
    }
}
