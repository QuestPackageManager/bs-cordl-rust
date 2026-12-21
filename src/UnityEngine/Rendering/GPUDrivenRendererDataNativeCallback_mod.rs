use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUDrivenRendererDataNativeCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUDrivenRendererDataNativeCallback", feature = "UnityEngine+Rendering+GPUDrivenRendererDataNativeCallback")]
    class GPUDrivenRendererDataNativeCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(rendererDataNative: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenRendererGroupDataNative>, meshes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Mesh>>>, materials: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Material>>>, callback: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenRendererDataCallback>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
