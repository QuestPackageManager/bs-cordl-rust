use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+AixStructs+ifreq_flags")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation.AixStructs", "ifreq_flags", feature = "System+Net+NetworkInformation+AixStructs+ifreq_flags")]
    struct ifreq_flags, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<20, u32>,
        }
        accessors {
            safe fn ifr_name, set_ifr_name: crate::System::Net::NetworkInformation::AixStructs::ifreq_flags__ifr_name_e__FixedBuffer = 0x0;
            safe fn ifru_flags, set_ifru_flags: u32 = 0x10;
        }
        types {
            #[cfg(feature = "System+Net+NetworkInformation+AixStructs+ifreq_flags+_ifr_name_e__FixedBuffer")]
            pub _ifr_name_e__FixedBuffer = crate::System::Net::NetworkInformation::AixStructs::ifreq_flags__ifr_name_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Net+NetworkInformation+AixStructs+ifreq_flags+_ifr_name_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation.AixStructs", "ifreq_flags/<ifr_name>e__FixedBuffer", feature = "System+Net+NetworkInformation+AixStructs+ifreq_flags+_ifr_name_e__FixedBuffer")]
    struct ifreq_flags__ifr_name_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<15, u8>,
        }
    }
}
