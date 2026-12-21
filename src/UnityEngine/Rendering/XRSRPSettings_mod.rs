use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+XRSRPSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "XRSRPSettings", feature = "UnityEngine+Rendering+XRSRPSettings")]
    class XRSRPSettings: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_enabled() -> bool;
            static fn get_eyeTextureDesc() -> crate::UnityEngine::RenderTextureDescriptor;
            static fn get_eyeTextureHeight() -> i32;
            static fn get_eyeTextureWidth() -> i32;
            static fn get_isDeviceActive() -> bool;
            static fn get_loadedDeviceName() -> __il::Gc<__il::Il2CppString>;
            static fn get_mirrorViewMode() -> i32;
            static fn get_occlusionMeshScale() -> f32;
            static fn get_supportedDevices() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn get_useVisibilityMesh() -> bool;
            static fn set_mirrorViewMode(value: i32);
            static fn set_occlusionMeshScale(value: f32);
            static fn set_useVisibilityMesh(value: bool);
        }
    }
}
