use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INoteControllerNoteDidStartDissolvingEvent")]
cordl_type! {
    #[il2cpp("", "INoteControllerNoteDidStartDissolvingEvent", feature = "INoteControllerNoteDidStartDissolvingEvent")]
    interface INoteControllerNoteDidStartDissolvingEvent, contract = INoteControllerNoteDidStartDissolvingEvent_Methods {
        methods {
            virtual(0) fn HandleNoteControllerNoteDidStartDissolving(noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>, duration: f32);
        }
    }
}
