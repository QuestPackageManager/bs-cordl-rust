use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+ResourceVersionedData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "ResourceVersionedData", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+ResourceVersionedData")]
    struct ResourceVersionedData {
        fields {
            pub written: bool,
            pub writePassId: i32,
            pub numReaders: i32,
        }
        methods {
            inst fn RegisterReadingPass(ctx: __il::Gc<__il::Il2CppObject>, h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, passId: i32, index: i32);
            inst fn RemoveReadingPass(ctx: __il::Gc<__il::Il2CppObject>, h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, passId: i32);
            inst fn SetWritingPass(ctx: __il::Gc<__il::Il2CppObject>, h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, passId: i32);
        }
    }
}
