use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PropertyChangedEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PropertyChangedEvent", feature = "UnityEngine+UIElements+PropertyChangedEvent")]
    class PropertyChangedEvent: crate::UnityEngine::UIElements::EventBase_1<__il::Gc<crate::UnityEngine::UIElements::PropertyChangedEvent>> {
        fields {
            pub _property_k__BackingField: crate::UnityEngine::UIElements::BindingId,
        }
        methods {
            static fn GetPooled(property: __il::ByRef<crate::UnityEngine::UIElements::BindingId>) -> __il::Gc<crate::UnityEngine::UIElements::PropertyChangedEvent>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_property() -> crate::UnityEngine::UIElements::BindingId;
            inst fn set_property(value: crate::UnityEngine::UIElements::BindingId);
        }
    }
}
