use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SelectableStateController")]
cordl_type! {
    #[il2cpp("", "SelectableStateController", feature = "SelectableStateController")]
    class SelectableStateController: crate::UnityEngine::MonoBehaviour, contract = SelectableStateController_Methods, marker = UnityObject {
        fields {
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub stateDidChangeEvent: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::SelectableStateController_ViewState, bool>>,
            pub _currentViewState_k__BackingField: crate::GlobalNamespace::SelectableStateController_ViewState,
        }
        types {
            #[cfg(feature = "SelectableStateController+ViewState")]
            pub ViewState = crate::GlobalNamespace::SelectableStateController_ViewState;
        }
        methods {
            ctor fn New();
            inst fn SetState(state: crate::GlobalNamespace::SelectableStateController_ViewState, animated: bool);
            inst fn _ctor() = ".ctor";
            inst fn add_stateDidChangeEvent(value: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::SelectableStateController_ViewState, bool>>);
            inst fn get_currentViewState() -> crate::GlobalNamespace::SelectableStateController_ViewState;
            inst fn get_tweeningManager() -> __il::Gc<crate::Tweening::TimeTweeningManager>;
            inst fn remove_stateDidChangeEvent(value: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::SelectableStateController_ViewState, bool>>);
            inst fn set_currentViewState(value: crate::GlobalNamespace::SelectableStateController_ViewState);
        }
    }
}
#[cfg(feature = "cordl_class_SelectableStateController+ViewState")]
cordl_type! {
    #[il2cpp("", "SelectableStateController/ViewState")]
    enum SelectableStateController_ViewState: i32 {
        Disabled = 3i32,
        Highlighted = 1i32,
        Normal = 0i32,
        Pressed = 2i32,
        Selected = 4i32,
        SelectedAndHighlighted = 5i32,
    }
}
