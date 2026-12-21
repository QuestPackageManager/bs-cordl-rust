use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+FileInfoResult")]
cordl_type! {
    #[il2cpp("Unity.IO.LowLevel.Unsafe", "FileInfoResult", feature = "Unity+IO+LowLevel+Unsafe+FileInfoResult")]
    struct FileInfoResult {
        fields {
            pub FileSize: i64,
            pub FileState: crate::Unity::IO::LowLevel::Unsafe::FileState,
        }
    }
}
