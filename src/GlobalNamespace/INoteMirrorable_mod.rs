use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INoteMirrorable")]
cordl_type! {
    #[il2cpp("", "INoteMirrorable", feature = "INoteMirrorable")]
    interface INoteMirrorable, contract = INoteMirrorable_Methods {
        methods {
            virtual(1) fn get_noteData() -> __il::Gc<crate::GlobalNamespace::NoteData>;
            virtual(2) fn get_noteDidStartDissolvingEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteControllerNoteDidStartDissolvingEvent>>>;
            virtual(0) fn get_noteTransform() -> __il::Gc<crate::UnityEngine::Transform>;
        }
    }
}
