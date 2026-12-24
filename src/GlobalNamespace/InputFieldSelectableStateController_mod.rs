use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_InputFieldSelectableStateController")]
cordl_type! {
    #[il2cpp("", "InputFieldSelectableStateController", feature = "InputFieldSelectableStateController")]
    class InputFieldSelectableStateController: crate::GlobalNamespace::SelectableStateController_1<__il::Gc<crate::HMUI::InputFieldView>>, marker = UnityObject {
        methods {
            inst fn HandleInputFieldSelectionStateDidChange(state: crate::HMUI::InputFieldView_SelectionState);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn ResolveSelectionState(state: crate::HMUI::InputFieldView_SelectionState, animated: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
