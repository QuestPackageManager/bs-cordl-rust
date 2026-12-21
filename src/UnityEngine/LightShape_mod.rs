use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LightShape")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightShape")]
    enum LightShape: i32 {
        Box = 2i32,
        Cone = 0i32,
        Pyramid = 1i32,
    }
}
