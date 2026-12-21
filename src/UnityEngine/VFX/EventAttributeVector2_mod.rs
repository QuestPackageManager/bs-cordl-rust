use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+EventAttributeVector2")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "EventAttributeVector2", feature = "UnityEngine+VFX+EventAttributeVector2")]
    class EventAttributeVector2: crate::UnityEngine::VFX::EventAttributeValue_1<crate::UnityEngine::Vector2> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
