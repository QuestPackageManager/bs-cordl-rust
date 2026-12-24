use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IGameNoteMirrorable")]
cordl_type! {
    #[il2cpp("", "IGameNoteMirrorable", feature = "IGameNoteMirrorable")]
    interface IGameNoteMirrorable, contract = IGameNoteMirrorable_Methods {
        implements {
            crate::GlobalNamespace::INoteMirrorable,
        }
        methods {
            virtual(2) fn get_gameplayType() -> crate::GlobalNamespace::NoteData_GameplayType;
            virtual(0) fn get_noteMovement() -> __il::Gc<crate::GlobalNamespace::NoteMovement>;
            virtual(1) fn get_noteVisualModifierType() -> crate::GlobalNamespace::NoteVisualModifierType;
        }
    }
}
