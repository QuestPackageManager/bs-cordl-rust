use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DebugSceneOverrideMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugSceneOverrideMode")]
    enum DebugSceneOverrideMode: i32 {
        None = 0i32,
        Overdraw = 1i32,
        ShadedWireframe = 4i32,
        SolidWireframe = 3i32,
        Wireframe = 2i32,
    }
}
