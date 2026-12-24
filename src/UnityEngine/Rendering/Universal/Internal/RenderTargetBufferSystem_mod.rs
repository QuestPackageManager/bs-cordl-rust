use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+RenderTargetBufferSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "RenderTargetBufferSystem", feature = "UnityEngine+Rendering+Universal+Internal+RenderTargetBufferSystem")]
    class RenderTargetBufferSystem: __il::Il2CppObject {
        fields {
            pub m_A: crate::UnityEngine::Rendering::Universal::Internal::RenderTargetBufferSystem_SwapBuffer,
            pub m_B: crate::UnityEngine::Rendering::Universal::Internal::RenderTargetBufferSystem_SwapBuffer,
            pub m_FilterMode: crate::UnityEngine::FilterMode,
            pub m_AllowMSAA: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+Internal+RenderTargetBufferSystem+SwapBuffer")]
            pub SwapBuffer = crate::UnityEngine::Rendering::Universal::Internal::RenderTargetBufferSystem_SwapBuffer;
        }
        methods {
            inst fn Clear();
            inst fn Dispose();
            inst fn EnableMSAA(enable: bool);
            inst fn GetBackBuffer(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn GetBufferA() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn GetFrontBuffer(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            inst fn PeekBackBuffer() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn ReAllocate(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn SetCameraSettings(desc: crate::UnityEngine::RenderTextureDescriptor, filterMode: crate::UnityEngine::FilterMode);
            inst fn Swap();
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_backBuffer() -> crate::UnityEngine::Rendering::Universal::Internal::RenderTargetBufferSystem_SwapBuffer as __il::ByRefMut<crate::UnityEngine::Rendering::Universal::Internal::RenderTargetBufferSystem_SwapBuffer>;
            inst fn get_frontBuffer() -> crate::UnityEngine::Rendering::Universal::Internal::RenderTargetBufferSystem_SwapBuffer as __il::ByRefMut<crate::UnityEngine::Rendering::Universal::Internal::RenderTargetBufferSystem_SwapBuffer>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+Internal+RenderTargetBufferSystem+SwapBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal.Internal", "RenderTargetBufferSystem/SwapBuffer", feature = "UnityEngine+Rendering+Universal+Internal+RenderTargetBufferSystem+SwapBuffer")]
    struct RenderTargetBufferSystem_SwapBuffer {
        fields {
            pub rtMSAA: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub rtResolve: __il::Gc<crate::UnityEngine::Rendering::RTHandle>,
            pub name: __il::Gc<__il::Il2CppString>,
            pub msaa: i32,
        }
    }
}
