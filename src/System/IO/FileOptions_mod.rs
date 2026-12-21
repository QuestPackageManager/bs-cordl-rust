use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+FileOptions")]
cordl_type! {
    #[il2cpp("System.IO", "FileOptions")]
    enum FileOptions: i32 {
        Asynchronous = 1073741824i32,
        DeleteOnClose = 67108864i32,
        Encrypted = 16384i32,
        None = 0i32,
        RandomAccess = 268435456i32,
        SequentialScan = 134217728i32,
        WriteThrough = -2147483648i32,
    }
}
