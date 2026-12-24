use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+InteractableTiltEffect")]
cordl_type! {
    #[il2cpp("HMUI", "InteractableTiltEffect", feature = "HMUI+InteractableTiltEffect")]
    class InteractableTiltEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerEnterHandler,
            crate::UnityEngine::EventSystems::IPointerMoveHandler,
        }
        fields {
            pub _rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _maxHorizontalRotation: f32,
            pub _maxVerticalRotation: f32,
            pub _prevLocalPoint: crate::UnityEngine::Vector2,
            pub _effectStrengthMultiplier: f32,
        }
        methods {
            inst fn ComputeNewTargetRotation(localPoint: crate::UnityEngine::Vector2) -> crate::UnityEngine::Quaternion;
            ctor fn New();
            inst fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnPointerMove(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn _ctor() = ".ctor";
            inst fn get_effectStrengthMultiplier() -> f32;
            inst fn set_effectStrengthMultiplier(value: f32);
        }
    }
}
