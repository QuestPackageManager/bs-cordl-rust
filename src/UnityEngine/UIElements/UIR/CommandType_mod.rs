use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+CommandType")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "CommandType")]
    enum CommandType: i32 {
        BeginDisable = 12i32,
        BlitToPreviousRT = 9i32,
        CutRenderChain = 14i32,
        Draw = 0i32,
        EndDisable = 13i32,
        Immediate = 2i32,
        ImmediateCull = 1i32,
        PopDefaultMaterial = 11i32,
        PopRenderTexture = 8i32,
        PopScissor = 6i32,
        PopView = 4i32,
        PushDefaultMaterial = 10i32,
        PushRenderTexture = 7i32,
        PushScissor = 5i32,
        PushView = 3i32,
    }
}
