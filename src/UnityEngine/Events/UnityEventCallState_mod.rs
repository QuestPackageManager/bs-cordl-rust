use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+UnityEventCallState")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "UnityEventCallState")]
    enum UnityEventCallState: i32 {
        EditorAndRuntime = 1i32,
        Off = 0i32,
        RuntimeOnly = 2i32,
    }
}
