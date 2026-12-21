use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+XRDevice")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRDevice", feature = "UnityEngine+XR+XRDevice")]
    class XRDevice: __il::Il2CppObject {
        methods {
            static fn InvokeDeviceLoaded(loadedDeviceName: __il::Gc<__il::Il2CppString>);
            static fn SetTrackingSpaceType(trackingSpaceType: crate::UnityEngine::XR::TrackingSpaceType) -> bool;
        }
    }
}
