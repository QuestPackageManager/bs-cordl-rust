use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+FileSystemRights")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "FileSystemRights")]
    enum FileSystemRights: i32 {
        ListDirectory = 1i32,
        CreateFiles = 2i32,
        AppendData = 4i32,
        ReadExtendedAttributes = 8i32,
        WriteExtendedAttributes = 16i32,
        ExecuteFile = 32i32,
        DeleteSubdirectoriesAndFiles = 64i32,
        ReadAttributes = 128i32,
        WriteAttributes = 256i32,
        Write = 278i32,
        Delete = 65536i32,
        ReadPermissions = 131072i32,
        Read = 131209i32,
        ReadAndExecute = 131241i32,
        Modify = 197055i32,
        ChangePermissions = 262144i32,
        TakeOwnership = 524288i32,
        Synchronize = 1048576i32,
        FullControl = 2032127i32,
        ;
        ReadData = ListDirectory,
        WriteData = CreateFiles,
        CreateDirectories = AppendData,
        Traverse = ExecuteFile,
    }
}
