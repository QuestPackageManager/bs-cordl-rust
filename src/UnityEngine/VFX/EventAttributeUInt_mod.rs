use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+EventAttributeUInt")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "EventAttributeUInt", feature = "UnityEngine+VFX+EventAttributeUInt")]
    class EventAttributeUInt: crate::UnityEngine::VFX::EventAttributeValue_1<u32> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
