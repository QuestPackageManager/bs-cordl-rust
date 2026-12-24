use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+Input+UIButtonSquishHelper")]
cordl_type! {
    #[il2cpp("OVR.Input", "UIButtonSquishHelper", feature = "OVR+Input+UIButtonSquishHelper")]
    class UIButtonSquishHelper: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerDownHandler,
            crate::UnityEngine::EventSystems::IPointerEnterHandler,
            crate::UnityEngine::EventSystems::IPointerExitHandler,
            crate::UnityEngine::EventSystems::IPointerUpHandler,
        }
        fields {
            pub _originalScale: crate::UnityEngine::Vector3,
            pub _button: __il::Gc<crate::UnityEngine::UI::Button>,
        }
        consts {
            _highlightAmount: f32 = 1.05f32;
            _squishAmount: f32 = 1.1f32;
        }
        methods {
            ctor fn New();
            inst fn OnPointerDown(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerExit(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerUp(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
