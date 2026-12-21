use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+EventAttributeFloat")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "EventAttributeFloat", feature = "UnityEngine+VFX+EventAttributeFloat")]
    class EventAttributeFloat: crate::UnityEngine::VFX::EventAttributeValue_1<f32> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
