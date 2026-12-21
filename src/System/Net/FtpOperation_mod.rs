use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+FtpOperation")]
cordl_type! {
    #[il2cpp("System.Net", "FtpOperation")]
    enum FtpOperation: i32 {
        AppendFile = 5i32,
        DeleteFile = 6i32,
        DownloadFile = 0i32,
        GetDateTimestamp = 7i32,
        GetFileSize = 8i32,
        ListDirectory = 1i32,
        ListDirectoryDetails = 2i32,
        MakeDirectory = 10i32,
        Other = 13i32,
        PrintWorkingDirectory = 12i32,
        RemoveDirectory = 11i32,
        Rename = 9i32,
        UploadFile = 3i32,
        UploadFileUnique = 4i32,
    }
}
