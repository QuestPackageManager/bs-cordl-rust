use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PacketOption")]
cordl_type! {
    #[il2cpp("", "PacketOption")]
    enum PacketOption: i32 {
        Encrypted = 1i32,
        None = 0i32,
        OnlyFirstDegreeConnections = 2i32,
    }
}
