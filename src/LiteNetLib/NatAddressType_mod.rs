use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+NatAddressType")]
cordl_type! {
    #[il2cpp("LiteNetLib", "NatAddressType")]
    enum NatAddressType: i32 {
        External = 1i32,
        Internal = 0i32,
    }
}
