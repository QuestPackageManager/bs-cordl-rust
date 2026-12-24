use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SignalOnPointerClick")]
cordl_type! {
    #[il2cpp("", "SignalOnPointerClick", feature = "SignalOnPointerClick")]
    class SignalOnPointerClick: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerClickHandler,
        }
        fields {
            pub _inputFieldClickedSignal: __il::Gc<crate::GlobalNamespace::Signal>,
        }
        methods {
            ctor fn New();
            inst fn OnPointerClick(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn _ctor() = ".ctor";
        }
    }
}
