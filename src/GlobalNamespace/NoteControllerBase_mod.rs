use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteControllerBase")]
cordl_type! {
    #[il2cpp("", "NoteControllerBase", feature = "NoteControllerBase")]
    class NoteControllerBase: crate::UnityEngine::MonoBehaviour {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_didInitEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerDidInitEvent>>>;
            virtual(7) fn get_noteData() -> __il::Gc<crate::GlobalNamespace::NoteData>;
            virtual(5) fn get_noteDidPassJumpThreeQuartersEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidPassJumpThreeQuartersEvent>>>;
            virtual(6) fn get_noteDidStartDissolvingEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidStartDissolvingEvent>>>;
        }
    }
}
