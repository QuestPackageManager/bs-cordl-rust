use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+EventAttributeBool")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "EventAttributeBool", feature = "UnityEngine+VFX+EventAttributeBool")]
    class EventAttributeBool: crate::UnityEngine::VFX::EventAttributeValue_1<bool> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
