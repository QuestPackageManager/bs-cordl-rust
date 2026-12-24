use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INoteControllerNoteDidPassJumpThreeQuartersEvent")]
cordl_type! {
    #[il2cpp("", "INoteControllerNoteDidPassJumpThreeQuartersEvent", feature = "INoteControllerNoteDidPassJumpThreeQuartersEvent")]
    interface INoteControllerNoteDidPassJumpThreeQuartersEvent, contract = INoteControllerNoteDidPassJumpThreeQuartersEvent_Methods {
        methods {
            virtual(0) fn HandleNoteControllerNoteDidPassJumpThreeQuarters(noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>);
        }
    }
}
