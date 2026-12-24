use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INoteVisualModifierTypeProvider")]
cordl_type! {
    #[il2cpp("", "INoteVisualModifierTypeProvider", feature = "INoteVisualModifierTypeProvider")]
    interface INoteVisualModifierTypeProvider, contract = INoteVisualModifierTypeProvider_Methods {
        methods {
            virtual(0) fn get_noteVisualModifierType() -> crate::GlobalNamespace::NoteVisualModifierType;
        }
    }
}
