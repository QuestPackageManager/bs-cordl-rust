use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedBytes16")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedBytes16", feature = "Unity+Collections+FixedBytes16")]
    struct FixedBytes16, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u8>,
        }
        accessors {
            safe fn byte0000, set_byte0000: u8 = 0x0;
            safe fn byte0001, set_byte0001: u8 = 0x1;
            safe fn byte0002, set_byte0002: u8 = 0x2;
            safe fn byte0003, set_byte0003: u8 = 0x3;
            safe fn byte0004, set_byte0004: u8 = 0x4;
            safe fn byte0005, set_byte0005: u8 = 0x5;
            safe fn byte0006, set_byte0006: u8 = 0x6;
            safe fn byte0007, set_byte0007: u8 = 0x7;
            safe fn byte0008, set_byte0008: u8 = 0x8;
            safe fn byte0009, set_byte0009: u8 = 0x9;
            safe fn byte0010, set_byte0010: u8 = 0xa;
            safe fn byte0011, set_byte0011: u8 = 0xb;
            safe fn byte0012, set_byte0012: u8 = 0xc;
            safe fn byte0013, set_byte0013: u8 = 0xd;
            safe fn byte0014, set_byte0014: u8 = 0xe;
            safe fn byte0015, set_byte0015: u8 = 0xf;
        }
    }
}
