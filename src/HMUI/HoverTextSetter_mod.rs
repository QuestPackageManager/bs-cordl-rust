use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+HoverTextSetter")]
cordl_type! {
    #[il2cpp("HMUI", "HoverTextSetter", feature = "HMUI+HoverTextSetter")]
    class HoverTextSetter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerEnterHandler,
            crate::UnityEngine::EventSystems::IPointerExitHandler,
        }
        fields {
            pub _hoverTextController: __il::Gc<crate::HMUI::HoverTextController>,
            pub _text: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn OnDisable();
            inst fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerExit(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn _ctor() = ".ctor";
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
