use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+DeliveryMethod")]
cordl_type! {
    #[il2cpp("LiteNetLib", "DeliveryMethod")]
    enum DeliveryMethod: u8 {
        ReliableOrdered = 2u8,
        ReliableSequenced = 3u8,
        ReliableUnordered = 0u8,
        Sequenced = 1u8,
        Unreliable = 4u8,
    }
}
