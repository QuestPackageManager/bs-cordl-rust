use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LightType")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightType")]
    enum LightType: i32 {
        Spot = 0i32,
        Directional = 1i32,
        Point = 2i32,
        Area = 3i32,
        Disc = 4i32,
        Pyramid = 5i32,
        Box = 6i32,
        Tube = 7i32,
        ;
        Rectangle = Area,
    }
}
