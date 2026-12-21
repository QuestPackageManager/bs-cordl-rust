use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+HideFlags")]
cordl_type! {
    #[il2cpp("UnityEngine", "HideFlags")]
    enum HideFlags: i32 {
        DontSave = 52i32,
        DontSaveInBuild = 16i32,
        DontSaveInEditor = 4i32,
        DontUnloadUnusedAsset = 32i32,
        HideAndDontSave = 61i32,
        HideInHierarchy = 1i32,
        HideInInspector = 2i32,
        None = 0i32,
        NotEditable = 8i32,
    }
}
