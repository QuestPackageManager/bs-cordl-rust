use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INoteDebrisDidFinishEvent")]
cordl_type! {
    #[il2cpp("", "INoteDebrisDidFinishEvent", feature = "INoteDebrisDidFinishEvent")]
    interface INoteDebrisDidFinishEvent, contract = INoteDebrisDidFinishEvent_Methods {
        methods {
            virtual(0) fn HandleNoteDebrisDidFinish(noteDebris: __il::Gc<crate::GlobalNamespace::NoteDebris>);
        }
    }
}
