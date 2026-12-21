use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+BufferDesc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "BufferDesc", feature = "UnityEngine+Rendering+RenderGraphModule+BufferDesc")]
    struct BufferDesc {
        fields {
            pub count: i32,
            pub stride: i32,
            pub name: __il::Gc<__il::Il2CppString>,
            pub target: crate::UnityEngine::GraphicsBuffer_Target,
            pub usageFlags: crate::UnityEngine::GraphicsBuffer_UsageFlags,
        }
        methods {
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor_GraphicsBuffer_Target1(count: i32, stride: i32, target: crate::UnityEngine::GraphicsBuffer_Target) = ".ctor";
            inst fn _ctor_i32_i32_0(count: i32, stride: i32) = ".ctor";
        }
    }
}
