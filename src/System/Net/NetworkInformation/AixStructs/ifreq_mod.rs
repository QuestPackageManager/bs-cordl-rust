use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+AixStructs+ifreq")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation.AixStructs", "ifreq", feature = "System+Net+NetworkInformation+AixStructs+ifreq")]
    struct ifreq, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<18, u8>,
        }
        types {
            #[cfg(feature = "System+Net+NetworkInformation+AixStructs+ifreq+_ifr_name_e__FixedBuffer")]
            pub _ifr_name_e__FixedBuffer = crate::System::Net::NetworkInformation::AixStructs::ifreq__ifr_name_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Net+NetworkInformation+AixStructs+ifreq+_ifr_name_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation.AixStructs", "ifreq/<ifr_name>e__FixedBuffer", feature = "System+Net+NetworkInformation+AixStructs+ifreq+_ifr_name_e__FixedBuffer")]
    struct ifreq__ifr_name_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<15, u8>,
        }
    }
}
