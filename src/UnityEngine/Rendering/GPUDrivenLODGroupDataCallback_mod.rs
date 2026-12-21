use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUDrivenLODGroupDataCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUDrivenLODGroupDataCallback", feature = "UnityEngine+Rendering+GPUDrivenLODGroupDataCallback")]
    class GPUDrivenLODGroupDataCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(lodGroupData: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenLODGroupData>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
