use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUDrivenCallbacks")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUDrivenCallbacks", feature = "UnityEngine+Rendering+GPUDrivenCallbacks")]
    class GPUDrivenCallbacks: __il::Il2CppObject {
        methods {
            static fn InvokeGPUDrivenLODGroupDataNativeCallback(callback: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenLODGroupDataNativeCallback>, lodGroupDataNative: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenLODGroupDataNative>, target: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenLODGroupDataCallback>);
            static fn InvokeGPUDrivenRendererDataNativeCallback(callback: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenRendererDataNativeCallback>, rendererDataNative: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenRendererGroupDataNative>, meshes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Mesh>>>, materials: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Material>>>, target: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenRendererDataCallback>);
        }
    }
}
