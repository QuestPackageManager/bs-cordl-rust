use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+AixStructs+ifreq_mtu")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation.AixStructs", "ifreq_mtu", feature = "System+Net+NetworkInformation+AixStructs+ifreq_mtu")]
    struct ifreq_mtu, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<20, u32>,
        }
        accessors {
            safe fn ifr_name, set_ifr_name: crate::System::Net::NetworkInformation::AixStructs::ifreq_mtu__ifr_name_e__FixedBuffer = 0x0;
            safe fn ifru_mtu, set_ifru_mtu: i32 = 0x10;
        }
        types {
            #[cfg(feature = "System+Net+NetworkInformation+AixStructs+ifreq_mtu+_ifr_name_e__FixedBuffer")]
            pub _ifr_name_e__FixedBuffer = crate::System::Net::NetworkInformation::AixStructs::ifreq_mtu__ifr_name_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Net+NetworkInformation+AixStructs+ifreq_mtu+_ifr_name_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation.AixStructs", "ifreq_mtu/<ifr_name>e__FixedBuffer", feature = "System+Net+NetworkInformation+AixStructs+ifreq_mtu+_ifr_name_e__FixedBuffer")]
    struct ifreq_mtu__ifr_name_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<15, u8>,
        }
    }
}
