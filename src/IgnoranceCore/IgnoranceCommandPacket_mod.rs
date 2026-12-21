use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IgnoranceCore+IgnoranceCommandPacket")]
cordl_type! {
    #[il2cpp("IgnoranceCore", "IgnoranceCommandPacket", feature = "IgnoranceCore+IgnoranceCommandPacket")]
    struct IgnoranceCommandPacket {
        fields {
            pub Type: crate::IgnoranceCore::IgnoranceCommandType,
            pub PeerId: u32,
        }
    }
}
