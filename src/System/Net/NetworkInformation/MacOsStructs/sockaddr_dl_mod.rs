use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+MacOsStructs+sockaddr_dl")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation.MacOsStructs", "sockaddr_dl", feature = "System+Net+NetworkInformation+MacOsStructs+sockaddr_dl")]
    struct sockaddr_dl {
        fields {
            pub sdl_len: u8,
            pub sdl_family: u8,
            pub sdl_index: u16,
            pub sdl_type: u8,
            pub sdl_nlen: u8,
            pub sdl_alen: u8,
            pub sdl_slen: u8,
            pub sdl_data: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn Read(ptr: crate::System::IntPtr);
        }
    }
}
