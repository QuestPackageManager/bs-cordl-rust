use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_ScrollbarEventHandler")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_ScrollbarEventHandler", feature = "TMPro+TMP_ScrollbarEventHandler")]
    class TMP_ScrollbarEventHandler: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IDeselectHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerClickHandler,
            crate::UnityEngine::EventSystems::ISelectHandler,
        }
        fields {
            pub isSelected: bool,
        }
        methods {
            ctor fn New();
            inst fn OnDeselect(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            inst fn OnPointerClick(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnSelect(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            inst fn _ctor() = ".ctor";
        }
    }
}
