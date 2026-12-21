use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+EventAttributeVector3")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "EventAttributeVector3", feature = "UnityEngine+VFX+EventAttributeVector3")]
    class EventAttributeVector3: crate::UnityEngine::VFX::EventAttributeValue_1<crate::UnityEngine::Vector3> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
