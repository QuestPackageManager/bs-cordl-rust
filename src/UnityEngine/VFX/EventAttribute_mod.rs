use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+EventAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "EventAttribute", feature = "UnityEngine+VFX+EventAttribute")]
    class EventAttribute: __il::Il2CppObject, contract = EventAttribute_Methods {
        fields {
            pub id: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
        }
        methods {
            abstract(4) fn ApplyToVFX(eventAttribute: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
