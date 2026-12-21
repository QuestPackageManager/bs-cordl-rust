use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSimpleJSON+JSONTextMode")]
cordl_type! {
    #[il2cpp("OVRSimpleJSON", "JSONTextMode")]
    enum JSONTextMode: i32 {
        Compact = 0i32,
        Indent = 1i32,
    }
}
