use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AsyncGPUReadback")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "AsyncGPUReadback", feature = "UnityEngine+Rendering+AsyncGPUReadback")]
    class AsyncGPUReadback: __il::Il2CppObject {
        methods {
            static fn Request_Action_1_0(src: __il::Gc<crate::UnityEngine::GraphicsBuffer>, callback: __il::Gc<crate::System::Action_1<crate::UnityEngine::Rendering::AsyncGPUReadbackRequest>>) -> crate::UnityEngine::Rendering::AsyncGPUReadbackRequest = "Request";
            static fn Request_Internal_GraphicsBuffer_1(buffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, data: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::Rendering::AsyncGPUReadbackRequest;
            static fn Request_Internal_GraphicsBuffer_1_Injected(buffer: crate::System::IntPtr, data: __il::Gc<__il::Il2CppObject>, ret: __il::ByRefMut<crate::UnityEngine::Rendering::AsyncGPUReadbackRequest>);
            static fn Request_Internal_GraphicsBuffer_2(src: __il::Gc<crate::UnityEngine::GraphicsBuffer>, _cordl_size: i32, offset: i32, data: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::Rendering::AsyncGPUReadbackRequest;
            static fn Request_Internal_GraphicsBuffer_2_Injected(src: crate::System::IntPtr, _cordl_size: i32, offset: i32, data: __il::Gc<__il::Il2CppObject>, ret: __il::ByRefMut<crate::UnityEngine::Rendering::AsyncGPUReadbackRequest>);
            static fn Request_i32_i32_Action_1_1(src: __il::Gc<crate::UnityEngine::GraphicsBuffer>, _cordl_size: i32, offset: i32, callback: __il::Gc<crate::System::Action_1<crate::UnityEngine::Rendering::AsyncGPUReadbackRequest>>) -> crate::UnityEngine::Rendering::AsyncGPUReadbackRequest = "Request";
        }
    }
}
