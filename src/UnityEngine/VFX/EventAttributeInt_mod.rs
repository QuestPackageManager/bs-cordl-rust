use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+EventAttributeInt")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "EventAttributeInt", feature = "UnityEngine+VFX+EventAttributeInt")]
    class EventAttributeInt: crate::UnityEngine::VFX::EventAttributeValue_1<i32> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
