use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGNet+Core+DeliveryMethod")]
cordl_type! {
    #[il2cpp("BGNet.Core", "DeliveryMethod")]
    enum DeliveryMethod: u8 {
        ReliableOrdered = 1u8,
        Unreliable = 0u8,
    }
}
