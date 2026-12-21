use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+OperationalStatus")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "OperationalStatus")]
    enum OperationalStatus: i32 {
        Dormant = 5i32,
        Down = 2i32,
        LowerLayerDown = 7i32,
        NotPresent = 6i32,
        Testing = 3i32,
        Unknown = 4i32,
        Up = 1i32,
    }
}
