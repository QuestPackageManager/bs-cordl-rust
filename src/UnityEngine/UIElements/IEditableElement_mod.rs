use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IEditableElement")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IEditableElement", feature = "UnityEngine+UIElements+IEditableElement")]
    interface IEditableElement, contract = IEditableElement_Methods {
        methods {
            virtual(1) fn get_editingEnded() -> __il::Gc<crate::System::Action>;
            virtual(0) fn get_editingStarted() -> __il::Gc<crate::System::Action>;
        }
    }
}
