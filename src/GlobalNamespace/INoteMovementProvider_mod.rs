use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INoteMovementProvider")]
cordl_type! {
    #[il2cpp("", "INoteMovementProvider", feature = "INoteMovementProvider")]
    interface INoteMovementProvider, contract = INoteMovementProvider_Methods {
        methods {
            virtual(0) fn get_noteMovement() -> __il::Gc<crate::GlobalNamespace::NoteMovement>;
        }
    }
}
