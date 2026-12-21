use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+MaterialPropertyType")]
cordl_type! {
    #[il2cpp("UnityEngine", "MaterialPropertyType")]
    enum MaterialPropertyType: i32 {
        ComputeBuffer = 6i32,
        ConstantBuffer = 5i32,
        Float = 0i32,
        Int = 1i32,
        Matrix = 3i32,
        Texture = 4i32,
        Vector = 2i32,
    }
}
