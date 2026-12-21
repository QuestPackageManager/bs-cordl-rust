use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoranceCore+IgnoranceConnectionEvent")]
cordl_type! {
    #[il2cpp("IgnoranceCore", "IgnoranceConnectionEvent", feature = "IgnoranceCore+IgnoranceConnectionEvent")]
    struct IgnoranceConnectionEvent {
        fields {
            pub EventType: u8,
            pub Port: u16,
            pub NativePeerId: u32,
            pub IP: __il::Gc<__il::Il2CppString>,
        }
        consts {
            DisconnectedEventType: u8 = 1u8;
            TimedOutEventType: u8 = 2u8;
        }
    }
}
