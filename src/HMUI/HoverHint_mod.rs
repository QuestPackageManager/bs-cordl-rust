use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+HoverHint")]
cordl_type! {
    #[il2cpp("HMUI", "HoverHint", feature = "HMUI+HoverHint")]
    class HoverHint: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerEnterHandler,
            crate::UnityEngine::EventSystems::IPointerExitHandler,
        }
        fields {
            pub _text: __il::Gc<__il::Il2CppString>,
            pub _hoverHintController: __il::Gc<crate::HMUI::HoverHintController>,
            pub _worldCornersTemp: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
        }
        methods {
            ctor fn New();
            inst fn OnDisable();
            inst fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerExit(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn _ctor() = ".ctor";
            inst fn get_size() -> crate::UnityEngine::Vector2;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_worldCenter() -> crate::UnityEngine::Vector3;
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
