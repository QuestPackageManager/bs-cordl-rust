use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUDrivenLODGroupDataNativeCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUDrivenLODGroupDataNativeCallback", feature = "UnityEngine+Rendering+GPUDrivenLODGroupDataNativeCallback")]
    class GPUDrivenLODGroupDataNativeCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(lodGroupDataNative: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenLODGroupDataNative>, callback: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenLODGroupDataCallback>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
