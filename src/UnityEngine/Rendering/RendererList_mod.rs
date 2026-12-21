use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RendererList")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RendererList", feature = "UnityEngine+Rendering+RendererList")]
    struct RendererList {
        fields {
            pub context: crate::System::UIntPtr,
            pub index: u32,
            pub frame: u32,
            pub _cordl_type: u32,
            pub contextID: u32,
        }
        methods {
            inst fn _ctor(ctx: crate::System::UIntPtr, indx: u32) = ".ctor";
            inst fn get_isValid() -> bool;
        }
    }
}
