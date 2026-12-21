use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+QueryTriggerInteraction")]
cordl_type! {
    #[il2cpp("UnityEngine", "QueryTriggerInteraction")]
    enum QueryTriggerInteraction: i32 {
        Collide = 2i32,
        Ignore = 1i32,
        UseGlobal = 0i32,
    }
}
