use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+Archive+ArchiveHandle")]
cordl_type! {
    #[il2cpp("Unity.IO.Archive", "ArchiveHandle", feature = "Unity+IO+Archive+ArchiveHandle")]
    struct ArchiveHandle {
        fields {
            pub Handle: u64,
        }
    }
}
