use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+CommandType")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "CommandType")]
    enum CommandType: i32 {
        BeginDisable = 9i32,
        CutRenderChain = 11i32,
        Draw = 0i32,
        EndDisable = 10i32,
        Immediate = 2i32,
        ImmediateCull = 1i32,
        PopDefaultMaterial = 8i32,
        PopScissor = 6i32,
        PopView = 4i32,
        PushDefaultMaterial = 7i32,
        PushScissor = 5i32,
        PushView = 3i32,
    }
}
