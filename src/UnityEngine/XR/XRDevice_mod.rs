use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+XRDevice")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRDevice", feature = "UnityEngine+XR+XRDevice")]
    class XRDevice: __il::Il2CppObject {
        methods {
            static fn DisableAutoXRCameraTracking(camera: __il::Gc<crate::UnityEngine::Camera>, disabled: bool);
            static fn DisableAutoXRCameraTracking_Injected(camera: crate::System::IntPtr, disabled: bool);
            static fn InvokeDeviceLoaded(loadedDeviceName: __il::Gc<__il::Il2CppString>);
            static fn SetTrackingSpaceType(trackingSpaceType: crate::UnityEngine::XR::TrackingSpaceType) -> bool;
        }
    }
}
