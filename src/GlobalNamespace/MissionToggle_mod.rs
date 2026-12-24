use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionToggle")]
cordl_type! {
    #[il2cpp("", "MissionToggle", feature = "MissionToggle")]
    class MissionToggle: crate::UnityEngine::EventSystems::UIBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerClickHandler,
            crate::UnityEngine::EventSystems::IPointerEnterHandler,
            crate::UnityEngine::EventSystems::IPointerExitHandler,
            crate::UnityEngine::EventSystems::ISubmitHandler,
        }
        fields {
            pub _missionToggleWasPressedSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _lockedImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _clearedImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _bgImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _strokeImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _vrInteractable: __il::Gc<crate::HMUI::Interactable>,
            pub _disabledColor: crate::UnityEngine::Color,
            pub _normalColor: crate::UnityEngine::Color,
            pub _invertColor: crate::UnityEngine::Color,
            pub _highlightColor: crate::UnityEngine::Color,
            pub selectionDidChangeEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionToggle>>>,
            pub _selected: bool,
            pub _highlighted: bool,
            pub _interactable: bool,
            pub _missionCleared: bool,
        }
        methods {
            inst fn ChangeHighlight(value: bool, ignoreCurrentValue: bool);
            inst fn ChangeSelection(value: bool, callSelectionDidChange: bool, ignoreCurrentValue: bool);
            inst fn InternalToggle();
            ctor fn New();
            virtual(21) fn OnPointerClick(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(23) fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(24) fn OnPointerExit(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(22) fn OnSubmit(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            inst fn RefreshUI();
            inst fn SetText(text: __il::Gc<__il::Il2CppString>);
            virtual(6) fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_selectionDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionToggle>>>);
            inst fn get_highlighted() -> bool;
            inst fn get_interactable() -> bool;
            inst fn get_selected() -> bool;
            inst fn remove_selectionDidChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionToggle>>>);
            inst fn set_interactable(value: bool);
            inst fn set_missionCleared(value: bool);
            inst fn set_selected(value: bool);
        }
    }
}
