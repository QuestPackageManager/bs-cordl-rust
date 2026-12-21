use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ENet+ENetCallbacks")]
cordl_type! {
    #[il2cpp("ENet", "ENetCallbacks", feature = "ENet+ENetCallbacks")]
    struct ENetCallbacks {
        fields {
            pub malloc: __il::Gc<crate::ENet::AllocCallback>,
            pub free: __il::Gc<crate::ENet::FreeCallback>,
            pub noMemory: __il::Gc<crate::ENet::NoMemoryCallback>,
        }
    }
}
