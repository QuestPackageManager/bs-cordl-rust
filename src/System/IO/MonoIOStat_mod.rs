use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+MonoIOStat")]
cordl_type! {
    #[il2cpp("System.IO", "MonoIOStat", feature = "System+IO+MonoIOStat")]
    struct MonoIOStat {
        fields {
            pub fileAttributes: crate::System::IO::FileAttributes,
            pub Length: i64,
            pub CreationTime: i64,
            pub LastAccessTime: i64,
            pub LastWriteTime: i64,
        }
    }
}
