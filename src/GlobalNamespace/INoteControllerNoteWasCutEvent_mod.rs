use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INoteControllerNoteWasCutEvent")]
cordl_type! {
    #[il2cpp("", "INoteControllerNoteWasCutEvent", feature = "INoteControllerNoteWasCutEvent")]
    interface INoteControllerNoteWasCutEvent, contract = INoteControllerNoteWasCutEvent_Methods {
        methods {
            virtual(0) fn HandleNoteControllerNoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
        }
    }
}
