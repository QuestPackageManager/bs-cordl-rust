use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+BaseEventData")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "BaseEventData", feature = "UnityEngine+EventSystems+BaseEventData")]
    class BaseEventData: crate::UnityEngine::EventSystems::AbstractEventData {
        fields {
            pub m_EventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>,
        }
        methods {
            ctor fn New(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>);
            inst fn _ctor(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>) = ".ctor";
            inst fn get_currentInputModule() -> __il::Gc<crate::UnityEngine::EventSystems::BaseInputModule>;
            inst fn get_selectedObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn set_selectedObject(value: __il::Gc<crate::UnityEngine::GameObject>);
        }
    }
}
