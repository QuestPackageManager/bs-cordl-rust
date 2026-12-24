use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INoteControllerNoteDidFinishJumpEvent")]
cordl_type! {
    #[il2cpp("", "INoteControllerNoteDidFinishJumpEvent", feature = "INoteControllerNoteDidFinishJumpEvent")]
    interface INoteControllerNoteDidFinishJumpEvent, contract = INoteControllerNoteDidFinishJumpEvent_Methods {
        methods {
            virtual(0) fn HandleNoteControllerNoteDidFinishJump(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
        }
    }
}
