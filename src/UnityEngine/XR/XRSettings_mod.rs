use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+XRSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRSettings", feature = "UnityEngine+XR+XRSettings")]
    class XRSettings: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+XR+XRSettings+StereoRenderingMode")]
            pub StereoRenderingMode = crate::UnityEngine::XR::XRSettings_StereoRenderingMode;
        }
        methods {
            static fn get_deviceEyeTextureDimension() -> crate::UnityEngine::Rendering::TextureDimension;
            static fn get_enabled() -> bool;
            static fn get_eyeTextureDesc() -> crate::UnityEngine::RenderTextureDescriptor;
            static fn get_eyeTextureDesc_Injected(ret: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>);
            static fn get_eyeTextureHeight() -> i32;
            static fn get_eyeTextureResolutionScale() -> f32;
            static fn get_eyeTextureWidth() -> i32;
            static fn get_isDeviceActive() -> bool;
            static fn get_loadedDeviceName() -> __il::Gc<__il::Il2CppString>;
            static fn get_loadedDeviceName_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_occlusionMaskScale() -> f32;
            static fn get_renderViewportScale() -> f32;
            static fn get_renderViewportScaleInternal() -> f32;
            static fn get_showDeviceView() -> bool;
            static fn get_stereoRenderingMode() -> crate::UnityEngine::XR::XRSettings_StereoRenderingMode;
            static fn get_supportedDevices() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn get_useOcclusionMesh() -> bool;
            static fn set_eyeTextureResolutionScale(value: f32);
            static fn set_renderViewportScale(value: f32);
            static fn set_renderViewportScaleInternal(value: f32);
            static fn set_showDeviceView(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+XRSettings+StereoRenderingMode")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRSettings/StereoRenderingMode")]
    enum XRSettings_StereoRenderingMode: i32 {
        MultiPass = 0i32,
        SinglePass = 1i32,
        SinglePassInstanced = 2i32,
        SinglePassMultiview = 3i32,
    }
}
