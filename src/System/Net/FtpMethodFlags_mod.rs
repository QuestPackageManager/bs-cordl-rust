use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+FtpMethodFlags")]
cordl_type! {
    #[il2cpp("System.Net", "FtpMethodFlags")]
    enum FtpMethodFlags: i32 {
        DoesNotTakeParameter = 16i32,
        HasHttpCommand = 128i32,
        IsDownload = 1i32,
        IsUpload = 2i32,
        MayTakeParameter = 8i32,
        MustChangeWorkingDirectoryToPath = 256i32,
        None = 0i32,
        ParameterIsDirectory = 32i32,
        ShouldParseForResponseUri = 64i32,
        TakesParameter = 4i32,
    }
}
