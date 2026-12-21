use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FieldPacking")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FieldPacking")]
    enum FieldPacking: i32 {
        NoPacking = 0i32,
        PackedFloat = 2i32,
        PackedUint = 3i32,
        R11G11B10 = 1i32,
    }
}
