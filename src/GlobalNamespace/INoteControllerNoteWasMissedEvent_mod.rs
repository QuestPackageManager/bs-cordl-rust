use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INoteControllerNoteWasMissedEvent")]
cordl_type! {
    #[il2cpp("", "INoteControllerNoteWasMissedEvent", feature = "INoteControllerNoteWasMissedEvent")]
    interface INoteControllerNoteWasMissedEvent, contract = INoteControllerNoteWasMissedEvent_Methods {
        methods {
            virtual(0) fn HandleNoteControllerNoteWasMissed(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
        }
    }
}
