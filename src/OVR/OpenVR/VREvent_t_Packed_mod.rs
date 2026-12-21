use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_t_Packed")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_t_Packed", feature = "OVR+OpenVR+VREvent_t_Packed")]
    struct VREvent_t_Packed, packed = 4 {
        fields {
            pub eventType: u32,
            pub trackedDeviceIndex: u32,
            pub eventAgeSeconds: f32,
            pub data: crate::OVR::OpenVR::VREvent_Data_t,
        }
        methods {
            inst fn Unpack(unpacked: __il::ByRefMut<crate::OVR::OpenVR::VREvent_t>);
            inst fn _ctor(unpacked: crate::OVR::OpenVR::VREvent_t) = ".ctor";
        }
    }
}
