use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoranceCore+PeerConnectionData")]
cordl_type! {
    #[il2cpp("IgnoranceCore", "PeerConnectionData", feature = "IgnoranceCore+PeerConnectionData")]
    struct PeerConnectionData {
        fields {
            pub Port: u16,
            pub NativePeerId: u32,
            pub IP: __il::Gc<__il::Il2CppString>,
        }
    }
}
