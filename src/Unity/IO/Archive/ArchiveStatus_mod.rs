use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+Archive+ArchiveStatus")]
cordl_type! {
    #[il2cpp("Unity.IO.Archive", "ArchiveStatus")]
    enum ArchiveStatus: i32 {
        Complete = 1i32,
        Failed = 2i32,
        InProgress = 0i32,
    }
}
