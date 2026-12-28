use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+ENetAddress")]
cordl_type! {
    #[il2cpp("ENet", "ENetAddress", feature = "ENet+ENetAddress")]
    struct ENetAddress, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<18, u16>,
        }
        accessors {
            safe fn port, set_port: u16 = 0x10;
        }
    }
}
