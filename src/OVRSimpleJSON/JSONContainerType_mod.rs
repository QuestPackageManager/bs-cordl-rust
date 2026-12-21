use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSimpleJSON+JSONContainerType")]
cordl_type! {
    #[il2cpp("OVRSimpleJSON", "JSONContainerType")]
    enum JSONContainerType: i32 {
        Array = 0i32,
        Object = 1i32,
    }
}
