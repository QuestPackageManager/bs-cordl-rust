use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+EventAttributeVector4")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "EventAttributeVector4", feature = "UnityEngine+VFX+EventAttributeVector4")]
    class EventAttributeVector4: crate::UnityEngine::VFX::EventAttributeValue_1<crate::UnityEngine::Vector4> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
