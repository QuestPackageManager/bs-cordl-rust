use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+BufferHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "BufferHandle", feature = "UnityEngine+Rendering+RenderGraphModule+BufferHandle")]
    struct BufferHandle {
        fields {
            pub handle: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle,
        }
        methods {
            inst fn IsValid() -> bool;
            inst fn _ctor_ByRef0(h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) = ".ctor";
            inst fn _ctor_i32__cordl_bool1(handle: i32, shared: bool) = ".ctor";
            static fn get_nullHandle() -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle;
            static fn op_Implicit(buffer: crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle) -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
        }
    }
}
