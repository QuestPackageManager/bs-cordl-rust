use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PrimitiveType")]
cordl_type! {
    #[il2cpp("UnityEngine", "PrimitiveType")]
    enum PrimitiveType: i32 {
        Capsule = 1i32,
        Cube = 3i32,
        Cylinder = 2i32,
        Plane = 4i32,
        Quad = 5i32,
        Sphere = 0i32,
    }
}
