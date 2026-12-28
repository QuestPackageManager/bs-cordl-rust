use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+ifa_ifu")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "ifa_ifu", feature = "System+Net+NetworkInformation+ifa_ifu")]
    struct ifa_ifu, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
        accessors {
            unsafe fn ifu_broadaddr, set_ifu_broadaddr: crate::System::IntPtr = 0x0;
            unsafe fn ifu_dstaddr, set_ifu_dstaddr: crate::System::IntPtr = 0x0;
        }
    }
}
