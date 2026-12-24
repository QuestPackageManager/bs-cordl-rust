use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INoteControllerDidInitEvent")]
cordl_type! {
    #[il2cpp("", "INoteControllerDidInitEvent", feature = "INoteControllerDidInitEvent")]
    interface INoteControllerDidInitEvent, contract = INoteControllerDidInitEvent_Methods {
        methods {
            virtual(0) fn HandleNoteControllerDidInit(noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>);
        }
    }
}
