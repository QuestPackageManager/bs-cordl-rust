use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+CommandFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "CommandFlags")]
    enum CommandFlags: i32 {
        None = 0i32,
        ForceRenderTypeBitOffset = 1i32,
        ForceRenderTypeSolid = 2i32,
        ForceRenderTypeTextured = 4i32,
        ForceRenderTypeText = 6i32,
        ForceRenderTypeSvgGradient = 8i32,
        ForceRenderTypeBits = 14i32,
        ForceSingleTextureSlot = 16i32,
        ;
        IsPremultiplied = ForceRenderTypeBitOffset,
    }
}
