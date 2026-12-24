use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INoteControllerNoteDidStartJumpEvent")]
cordl_type! {
    #[il2cpp("", "INoteControllerNoteDidStartJumpEvent", feature = "INoteControllerNoteDidStartJumpEvent")]
    interface INoteControllerNoteDidStartJumpEvent, contract = INoteControllerNoteDidStartJumpEvent_Methods {
        methods {
            virtual(0) fn HandleNoteControllerNoteDidStartJump(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
        }
    }
}
