use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_InputActionManifestLoad_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_InputActionManifestLoad_t", feature = "OVR+OpenVR+VREvent_InputActionManifestLoad_t")]
    struct VREvent_InputActionManifestLoad_t {
        fields {
            pub pathAppKey: u64,
            pub pathMessage: u64,
            pub pathMessageParam: u64,
            pub pathManifestPath: u64,
        }
    }
}
