use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SearchType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SearchType")]
    enum SearchType: i32 {
        BuiltinExtraPath = 2i32,
        BuiltinPath = 1i32,
        ProjectPath = 0i32,
        ShaderName = 3i32,
    }
}
