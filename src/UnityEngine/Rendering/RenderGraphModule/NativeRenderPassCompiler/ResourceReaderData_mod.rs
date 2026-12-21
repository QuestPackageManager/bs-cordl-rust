use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+ResourceReaderData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "ResourceReaderData", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+ResourceReaderData")]
    struct ResourceReaderData {
        fields {
            pub passId: i32,
            pub inputSlot: i32,
        }
        methods {
            inst fn _ctor(_passId: i32, _inputSlot: i32) = ".ctor";
        }
    }
}
