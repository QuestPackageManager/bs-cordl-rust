use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CommandBufferPool")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CommandBufferPool", feature = "UnityEngine+Rendering+CommandBufferPool")]
    class CommandBufferPool: __il::Il2CppObject {
        methods {
            static fn Get_0() -> __il::Gc<crate::UnityEngine::Rendering::CommandBuffer> = "Get";
            static fn Get_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Rendering::CommandBuffer> = "Get";
            static fn Release(buffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
        }
    }
}
