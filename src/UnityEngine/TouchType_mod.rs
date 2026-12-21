use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TouchType")]
cordl_type! {
    #[il2cpp("UnityEngine", "TouchType")]
    enum TouchType: i32 {
        Direct = 0i32,
        Indirect = 1i32,
        Stylus = 2i32,
    }
}
