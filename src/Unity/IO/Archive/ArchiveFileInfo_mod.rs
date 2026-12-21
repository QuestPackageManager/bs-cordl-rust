use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+Archive+ArchiveFileInfo")]
cordl_type! {
    #[il2cpp("Unity.IO.Archive", "ArchiveFileInfo", feature = "Unity+IO+Archive+ArchiveFileInfo")]
    struct ArchiveFileInfo {
        fields {
            pub Filename: __il::Gc<__il::Il2CppString>,
            pub FileSize: u64,
        }
    }
}
