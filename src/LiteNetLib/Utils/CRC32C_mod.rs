use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+Utils+CRC32C")]
cordl_type! {
    #[il2cpp("LiteNetLib.Utils", "CRC32C", feature = "LiteNetLib+Utils+CRC32C")]
    class CRC32C: __il::Il2CppObject {
        consts {
            ChecksumSize: i32 = 4i32;
            Poly: u32 = 2197175160u32;
        }
        methods {
            static fn Compute(input: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) -> u32;
        }
    }
}
