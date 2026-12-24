use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+HoverHintPanel")]
cordl_type! {
    #[il2cpp("HMUI", "HoverHintPanel", feature = "HMUI+HoverHintPanel")]
    class HoverHintPanel: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerEnterHandler,
            crate::UnityEngine::EventSystems::IPointerExitHandler,
        }
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _padding: crate::UnityEngine::Vector2,
            pub _containerPadding: crate::UnityEngine::Vector2,
            pub _separator: f32,
            pub _zOffset: f32,
            pub _raycaster: __il::Gc<crate::UnityEngine::EventSystems::BaseRaycaster>,
            pub _isShown_k__BackingField: bool,
            pub _isPointerOver_k__BackingField: bool,
            pub pointerDidEnterEvent: __il::Gc<crate::System::Action>,
            pub pointerDidExitEvent: __il::Gc<crate::System::Action>,
        }
        methods {
            inst fn Awake();
            inst fn CalculatePanelPosition(containerSize: crate::UnityEngine::Vector2, spawnRect: crate::UnityEngine::Rect, panelSize: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            inst fn Hide();
            ctor fn New();
            inst fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerExit(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn SetHoverable(isHoverable: bool);
            inst fn Show(text: __il::Gc<__il::Il2CppString>, parent: __il::Gc<crate::UnityEngine::Transform>, containerSize: crate::UnityEngine::Vector2, spawnRect: crate::UnityEngine::Rect);
            inst fn _ctor() = ".ctor";
            inst fn add_pointerDidEnterEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_pointerDidExitEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_isPointerOver() -> bool;
            inst fn get_isShown() -> bool;
            inst fn remove_pointerDidEnterEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_pointerDidExitEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_isPointerOver(value: bool);
            inst fn set_isShown(value: bool);
        }
    }
}
