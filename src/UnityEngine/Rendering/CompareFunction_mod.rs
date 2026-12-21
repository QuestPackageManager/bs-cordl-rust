use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CompareFunction")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CompareFunction")]
    enum CompareFunction: i32 {
        Always = 8i32,
        Disabled = 0i32,
        Equal = 3i32,
        Greater = 5i32,
        GreaterEqual = 7i32,
        Less = 2i32,
        LessEqual = 4i32,
        Never = 1i32,
        NotEqual = 6i32,
    }
}
