use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUDrivenRendererDataCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUDrivenRendererDataCallback", feature = "UnityEngine+Rendering+GPUDrivenRendererDataCallback")]
    class GPUDrivenRendererDataCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(rendererData: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenRendererGroupData>, meshes: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::Mesh>>>, materials: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::Material>>>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
