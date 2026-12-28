use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRSpatialAnchorError")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRSpatialAnchorError")]
    enum EVRSpatialAnchorError: i32 {
        Success = 0i32,
        Internal = 1i32,
        UnknownHandle = 2i32,
        ArrayTooSmall = 3i32,
        InvalidDescriptorChar = 4i32,
        NotYetAvailable = 5i32,
        NotAvailableInThisUniverse = 6i32,
        PermanentlyUnavailable = 7i32,
        WrongDriver = 8i32,
        DescriptorTooLong = 9i32,
        Unknown = 10i32,
        NoRoomCalibration = 11i32,
        InvalidArgument = 12i32,
        UnknownDriver = 13i32,
    }
}
