use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedBytes64Align8")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedBytes64Align8", feature = "Unity+Collections+FixedBytes64Align8")]
    struct FixedBytes64Align8, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<64, u64>,
        }
        accessors {
            safe fn offset0000, set_offset0000: crate::Unity::Collections::FixedBytes16Align8 = 0x0;
            safe fn offset0016, set_offset0016: crate::Unity::Collections::FixedBytes16Align8 = 0x10;
            safe fn offset0032, set_offset0032: crate::Unity::Collections::FixedBytes16Align8 = 0x20;
            safe fn offset0048, set_offset0048: crate::Unity::Collections::FixedBytes16Align8 = 0x30;
        }
    }
}
