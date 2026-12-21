use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+EventAttributeColor")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "EventAttributeColor", feature = "UnityEngine+VFX+EventAttributeColor")]
    class EventAttributeColor: crate::UnityEngine::VFX::EventAttributeVector3 {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
