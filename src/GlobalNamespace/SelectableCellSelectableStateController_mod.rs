use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SelectableCellSelectableStateController")]
cordl_type! {
    #[il2cpp("", "SelectableCellSelectableStateController", feature = "SelectableCellSelectableStateController")]
    class SelectableCellSelectableStateController: crate::GlobalNamespace::SelectableStateController_1<__il::Gc<crate::HMUI::SelectableCell>>, marker = UnityObject {
        methods {
            inst fn HandleSelectableCellHighlightDidChange(selectableCell: __il::Gc<crate::HMUI::SelectableCell>, transitionType: crate::HMUI::SelectableCell_TransitionType);
            inst fn HandleSelectableCellInteractableDidChange(interactableCell: __il::Gc<crate::HMUI::Interactable>, interactable: bool);
            inst fn HandleSelectableCellSelectionStateDidChange(selectableCell: __il::Gc<crate::HMUI::SelectableCell>, transitionType: crate::HMUI::SelectableCell_TransitionType, owner: __il::Gc<__il::Il2CppObject>);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn ResolveState(selectableCell: __il::Gc<crate::HMUI::SelectableCell>, transitionType: crate::HMUI::SelectableCell_TransitionType);
            inst fn _ctor() = ".ctor";
        }
    }
}
