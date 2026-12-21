use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CommandBufferExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CommandBufferExtensions", feature = "UnityEngine+Rendering+CommandBufferExtensions")]
    class CommandBufferExtensions: __il::Il2CppObject {
        methods {
            static fn Internal_SwitchIntoFastMemory(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, rt: __il::ByRefMut<crate::UnityEngine::Rendering::RenderTargetIdentifier>, fastMemoryFlags: crate::UnityEngine::Rendering::FastMemoryFlags, residency: f32, copyContents: bool);
            static fn Internal_SwitchIntoFastMemory_Injected(cmd: crate::System::IntPtr, rt: __il::ByRefMut<crate::UnityEngine::Rendering::RenderTargetIdentifier>, fastMemoryFlags: crate::UnityEngine::Rendering::FastMemoryFlags, residency: f32, copyContents: bool);
            static fn Internal_SwitchOutOfFastMemory(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, rt: __il::ByRefMut<crate::UnityEngine::Rendering::RenderTargetIdentifier>, copyContents: bool);
            static fn Internal_SwitchOutOfFastMemory_Injected(cmd: crate::System::IntPtr, rt: __il::ByRefMut<crate::UnityEngine::Rendering::RenderTargetIdentifier>, copyContents: bool);
            static fn SwitchIntoFastMemory(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, rid: crate::UnityEngine::Rendering::RenderTargetIdentifier, fastMemoryFlags: crate::UnityEngine::Rendering::FastMemoryFlags, residency: f32, copyContents: bool);
            static fn SwitchOutOfFastMemory(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, rid: crate::UnityEngine::Rendering::RenderTargetIdentifier, copyContents: bool);
        }
    }
}
