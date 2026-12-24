use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+SelectableCell")]
cordl_type! {
    #[il2cpp("HMUI", "SelectableCell", feature = "HMUI+SelectableCell")]
    class SelectableCell: crate::HMUI::Interactable, contract = SelectableCell_Methods, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerClickHandler,
            crate::UnityEngine::EventSystems::IPointerEnterHandler,
            crate::UnityEngine::EventSystems::IPointerExitHandler,
            crate::UnityEngine::EventSystems::ISubmitHandler,
        }
        fields {
            pub _wasPressedSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub selectionDidChangeEvent: __il::Gc<crate::System::Action_3<__il::Gc<crate::HMUI::SelectableCell>, crate::HMUI::SelectableCell_TransitionType, __il::Gc<__il::Il2CppObject>>>,
            pub highlightDidChangeEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::SelectableCell>, crate::HMUI::SelectableCell_TransitionType>>,
            pub nonInteractableCellWasPressedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::SelectableCell>>>,
            pub _highlighted_k__BackingField: bool,
            pub _selected_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "HMUI+SelectableCell+TransitionType")]
            pub TransitionType = crate::HMUI::SelectableCell_TransitionType;
        }
        methods {
            inst fn ClearHighlight(transitionType: crate::HMUI::SelectableCell_TransitionType);
            virtual(23) fn HighlightDidChange(transitionType: crate::HMUI::SelectableCell_TransitionType);
            abstract(21) fn InternalToggle();
            ctor fn New();
            virtual(7) fn OnDisable();
            virtual(24) fn OnPointerClick(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(26) fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(27) fn OnPointerExit(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(25) fn OnSubmit(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            virtual(22) fn SelectionDidChange(transitionType: crate::HMUI::SelectableCell_TransitionType);
            inst fn SetHighlight(value: bool, transitionType: crate::HMUI::SelectableCell_TransitionType, ignoreCurrentValue: bool);
            inst fn SetSelected(value: bool, transitionType: crate::HMUI::SelectableCell_TransitionType, changeOwner: __il::Gc<__il::Il2CppObject>, ignoreCurrentValue: bool);
            virtual(6) fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_highlightDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::SelectableCell>, crate::HMUI::SelectableCell_TransitionType>>);
            inst fn add_nonInteractableCellWasPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::SelectableCell>>>);
            inst fn add_selectionDidChangeEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::HMUI::SelectableCell>, crate::HMUI::SelectableCell_TransitionType, __il::Gc<__il::Il2CppObject>>>);
            inst fn get_highlighted() -> bool;
            inst fn get_selected() -> bool;
            inst fn remove_highlightDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::HMUI::SelectableCell>, crate::HMUI::SelectableCell_TransitionType>>);
            inst fn remove_nonInteractableCellWasPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::SelectableCell>>>);
            inst fn remove_selectionDidChangeEvent(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::HMUI::SelectableCell>, crate::HMUI::SelectableCell_TransitionType, __il::Gc<__il::Il2CppObject>>>);
            inst fn set_highlighted(value: bool);
            inst fn set_selected(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+SelectableCell+TransitionType")]
cordl_type! {
    #[il2cpp("HMUI", "SelectableCell/TransitionType")]
    enum SelectableCell_TransitionType: i32 {
        Animated = 1i32,
        Instant = 0i32,
    }
}
