use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INoteControllerNoteDidDissolveEvent")]
cordl_type! {
    #[il2cpp("", "INoteControllerNoteDidDissolveEvent", feature = "INoteControllerNoteDidDissolveEvent")]
    interface INoteControllerNoteDidDissolveEvent, contract = INoteControllerNoteDidDissolveEvent_Methods {
        methods {
            virtual(0) fn HandleNoteControllerNoteDidDissolve(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
        }
    }
}
