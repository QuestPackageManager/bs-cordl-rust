use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedBytes128Align8")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedBytes128Align8", feature = "Unity+Collections+FixedBytes128Align8")]
    struct FixedBytes128Align8, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<128, u64>,
        }
        accessors {
            safe fn offset0000, set_offset0000: crate::Unity::Collections::FixedBytes16Align8 = 0x0;
            safe fn offset0016, set_offset0016: crate::Unity::Collections::FixedBytes16Align8 = 0x10;
            safe fn offset0032, set_offset0032: crate::Unity::Collections::FixedBytes16Align8 = 0x20;
            safe fn offset0048, set_offset0048: crate::Unity::Collections::FixedBytes16Align8 = 0x30;
            safe fn offset0064, set_offset0064: crate::Unity::Collections::FixedBytes16Align8 = 0x40;
            safe fn offset0080, set_offset0080: crate::Unity::Collections::FixedBytes16Align8 = 0x50;
            safe fn offset0096, set_offset0096: crate::Unity::Collections::FixedBytes16Align8 = 0x60;
            safe fn offset0112, set_offset0112: crate::Unity::Collections::FixedBytes16Align8 = 0x70;
        }
    }
}
