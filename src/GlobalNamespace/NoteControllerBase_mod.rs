use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteControllerBase")]
cordl_type! {
    #[il2cpp("", "NoteControllerBase", feature = "NoteControllerBase")]
    class NoteControllerBase: crate::UnityEngine::MonoBehaviour, contract = NoteControllerBase_Methods, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(4) fn get_didInitEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerDidInitEvent>>>;
            abstract(7) fn get_noteData() -> __il::Gc<crate::GlobalNamespace::NoteData>;
            abstract(5) fn get_noteDidPassJumpThreeQuartersEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidPassJumpThreeQuartersEvent>>>;
            abstract(6) fn get_noteDidStartDissolvingEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidStartDissolvingEvent>>>;
        }
    }
}
