use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Interop")]
cordl_type! {
    #[il2cpp("", "Interop", feature = "Interop")]
    class Interop: __il::Il2CppObject {
        types {
            #[cfg(feature = "Interop+Error")]
            pub Error = crate::GlobalNamespace::Interop_Error;
            #[cfg(feature = "Interop+ErrorInfo")]
            pub ErrorInfo = crate::GlobalNamespace::Interop_ErrorInfo;
            #[cfg(feature = "Interop+Sys")]
            pub Sys = crate::GlobalNamespace::Interop_Sys;
        }
        methods {
            static fn CheckIo_i32_1(result: i32, path: __il::Gc<__il::Il2CppString>, isDirectory: bool, errorRewriter: __il::Gc<crate::System::Func_2<crate::GlobalNamespace::Interop_ErrorInfo, crate::GlobalNamespace::Interop_ErrorInfo>>) -> i32 = "CheckIo";
            static fn CheckIo_i64_0(result: i64, path: __il::Gc<__il::Il2CppString>, isDirectory: bool, errorRewriter: __il::Gc<crate::System::Func_2<crate::GlobalNamespace::Interop_ErrorInfo, crate::GlobalNamespace::Interop_ErrorInfo>>) -> i64 = "CheckIo";
            static fn GetExceptionForIoErrno(errorInfo: crate::GlobalNamespace::Interop_ErrorInfo, path: __il::Gc<__il::Il2CppString>, isDirectory: bool) -> __il::Gc<crate::System::Exception>;
            static fn GetIOException(errorInfo: crate::GlobalNamespace::Interop_ErrorInfo) -> __il::Gc<crate::System::Exception>;
            static fn GetRandomBytes(buffer: __il::Gc<__il::Il2CppObject>, length: i32);
            static fn ThrowExceptionForIoErrno(errorInfo: crate::GlobalNamespace::Interop_ErrorInfo, path: __il::Gc<__il::Il2CppString>, isDirectory: bool, errorRewriter: __il::Gc<crate::System::Func_2<crate::GlobalNamespace::Interop_ErrorInfo, crate::GlobalNamespace::Interop_ErrorInfo>>);
        }
    }
}
#[cfg(feature = "cordl_class_Interop+Error")]
cordl_type! {
    #[il2cpp("", "Interop/Error")]
    enum Interop_Error: i32 {
        SUCCESS = 0i32,
        _cordl_E2BIG = 65537i32 => "E2BIG",
        _cordl_EACCES = 65538i32 => "EACCES",
        _cordl_EADDRINUSE = 65539i32 => "EADDRINUSE",
        _cordl_EADDRNOTAVAIL = 65540i32 => "EADDRNOTAVAIL",
        _cordl_EAFNOSUPPORT = 65541i32 => "EAFNOSUPPORT",
        _cordl_EAGAIN = 65542i32 => "EAGAIN",
        _cordl_EALREADY = 65543i32 => "EALREADY",
        _cordl_EBADF = 65544i32 => "EBADF",
        _cordl_EBADMSG = 65545i32 => "EBADMSG",
        _cordl_EBUSY = 65546i32 => "EBUSY",
        _cordl_ECANCELED = 65547i32 => "ECANCELED",
        _cordl_ECHILD = 65548i32 => "ECHILD",
        _cordl_ECONNABORTED = 65549i32 => "ECONNABORTED",
        _cordl_ECONNREFUSED = 65550i32 => "ECONNREFUSED",
        _cordl_ECONNRESET = 65551i32 => "ECONNRESET",
        _cordl_EDEADLK = 65552i32 => "EDEADLK",
        _cordl_EDESTADDRREQ = 65553i32 => "EDESTADDRREQ",
        _cordl_EDOM = 65554i32 => "EDOM",
        _cordl_EDQUOT = 65555i32 => "EDQUOT",
        _cordl_EEXIST = 65556i32 => "EEXIST",
        _cordl_EFAULT = 65557i32 => "EFAULT",
        _cordl_EFBIG = 65558i32 => "EFBIG",
        _cordl_EHOSTUNREACH = 65559i32 => "EHOSTUNREACH",
        _cordl_EIDRM = 65560i32 => "EIDRM",
        _cordl_EILSEQ = 65561i32 => "EILSEQ",
        _cordl_EINPROGRESS = 65562i32 => "EINPROGRESS",
        _cordl_EINTR = 65563i32 => "EINTR",
        _cordl_EINVAL = 65564i32 => "EINVAL",
        _cordl_EIO = 65565i32 => "EIO",
        _cordl_EISCONN = 65566i32 => "EISCONN",
        _cordl_EISDIR = 65567i32 => "EISDIR",
        _cordl_ELOOP = 65568i32 => "ELOOP",
        _cordl_EMFILE = 65569i32 => "EMFILE",
        _cordl_EMLINK = 65570i32 => "EMLINK",
        _cordl_EMSGSIZE = 65571i32 => "EMSGSIZE",
        _cordl_EMULTIHOP = 65572i32 => "EMULTIHOP",
        _cordl_ENAMETOOLONG = 65573i32 => "ENAMETOOLONG",
        _cordl_ENETDOWN = 65574i32 => "ENETDOWN",
        _cordl_ENETRESET = 65575i32 => "ENETRESET",
        _cordl_ENETUNREACH = 65576i32 => "ENETUNREACH",
        _cordl_ENFILE = 65577i32 => "ENFILE",
        _cordl_ENOBUFS = 65578i32 => "ENOBUFS",
        _cordl_ENODEV = 65580i32 => "ENODEV",
        _cordl_ENOENT = 65581i32 => "ENOENT",
        _cordl_ENOEXEC = 65582i32 => "ENOEXEC",
        _cordl_ENOLCK = 65583i32 => "ENOLCK",
        _cordl_ENOLINK = 65584i32 => "ENOLINK",
        _cordl_ENOMEM = 65585i32 => "ENOMEM",
        _cordl_ENOMSG = 65586i32 => "ENOMSG",
        _cordl_ENOPROTOOPT = 65587i32 => "ENOPROTOOPT",
        _cordl_ENOSPC = 65588i32 => "ENOSPC",
        _cordl_ENOSYS = 65591i32 => "ENOSYS",
        _cordl_ENOTCONN = 65592i32 => "ENOTCONN",
        _cordl_ENOTDIR = 65593i32 => "ENOTDIR",
        _cordl_ENOTEMPTY = 65594i32 => "ENOTEMPTY",
        _cordl_ENOTSOCK = 65596i32 => "ENOTSOCK",
        _cordl_ENOTSUP = 65597i32 => "ENOTSUP",
        _cordl_ENOTTY = 65598i32 => "ENOTTY",
        _cordl_ENXIO = 65599i32 => "ENXIO",
        _cordl_EOVERFLOW = 65600i32 => "EOVERFLOW",
        _cordl_EPERM = 65602i32 => "EPERM",
        _cordl_EPIPE = 65603i32 => "EPIPE",
        _cordl_EPROTO = 65604i32 => "EPROTO",
        _cordl_EPROTONOSUPPORT = 65605i32 => "EPROTONOSUPPORT",
        _cordl_EPROTOTYPE = 65606i32 => "EPROTOTYPE",
        _cordl_ERANGE = 65607i32 => "ERANGE",
        _cordl_EROFS = 65608i32 => "EROFS",
        _cordl_ESPIPE = 65609i32 => "ESPIPE",
        _cordl_ESRCH = 65610i32 => "ESRCH",
        _cordl_ESTALE = 65611i32 => "ESTALE",
        _cordl_ETIMEDOUT = 65613i32 => "ETIMEDOUT",
        _cordl_ETXTBSY = 65614i32 => "ETXTBSY",
        _cordl_EXDEV = 65615i32 => "EXDEV",
        _cordl_ESOCKTNOSUPPORT = 65630i32 => "ESOCKTNOSUPPORT",
        _cordl_EPFNOSUPPORT = 65632i32 => "EPFNOSUPPORT",
        _cordl_ESHUTDOWN = 65644i32 => "ESHUTDOWN",
        _cordl_EHOSTDOWN = 65648i32 => "EHOSTDOWN",
        _cordl_ENODATA = 65649i32 => "ENODATA",
        ;
        _cordl_EWOULDBLOCK = _cordl_EAGAIN => "EWOULDBLOCK",
        _cordl_EOPNOTSUPP = _cordl_ENOTSUP => "EOPNOTSUPP",
    }
}
#[cfg(feature = "cordl_class_Interop+ErrorInfo")]
cordl_type! {
    #[il2cpp("", "Interop/ErrorInfo", feature = "Interop+ErrorInfo")]
    struct Interop_ErrorInfo {
        fields {
            pub _error: crate::GlobalNamespace::Interop_Error,
            pub _rawErrno: i32,
        }
        methods {
            inst fn GetErrorMessage() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Interop_Error1(error: crate::GlobalNamespace::Interop_Error) = ".ctor";
            inst fn _ctor_i32_0(_cordl_errno: i32) = ".ctor";
            inst fn get_Error() -> crate::GlobalNamespace::Interop_Error;
            inst fn get_RawErrno() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Interop+Sys")]
cordl_type! {
    #[il2cpp("", "Interop/Sys", feature = "Interop+Sys")]
    class Interop_Sys: __il::Il2CppObject {
        types {
            #[cfg(feature = "Interop+Sys+DirectoryEntry")]
            pub DirectoryEntry = crate::GlobalNamespace::Interop_Sys_DirectoryEntry;
            #[cfg(feature = "Interop+Sys+FileStatus")]
            pub FileStatus = crate::GlobalNamespace::Interop_Sys_FileStatus;
            #[cfg(feature = "Interop+Sys+FileStatusFlags")]
            pub FileStatusFlags = crate::GlobalNamespace::Interop_Sys_FileStatusFlags;
            #[cfg(feature = "Interop+Sys+NodeType")]
            pub NodeType = crate::GlobalNamespace::Interop_Sys_NodeType;
            #[cfg(feature = "Interop+Sys+Permissions")]
            pub Permissions = crate::GlobalNamespace::Interop_Sys_Permissions;
        }
        methods {
            static fn CloseDir(dir: crate::System::IntPtr) -> i32;
            static fn ConvertErrorPalToPlatform(error: crate::GlobalNamespace::Interop_Error) -> i32;
            static fn ConvertErrorPlatformToPal(platformErrno: i32) -> crate::GlobalNamespace::Interop_Error;
            static fn CopyFile(source: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeFileHandle>, destination: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeFileHandle>) -> i32;
            static fn DoubleToString(value: f64, format: __il::Gc<__il::Il2CppObject>, buffer: __il::Gc<__il::Il2CppObject>, bufferLength: i32) -> i32;
            static fn GetEGid() -> u32;
            static fn GetEUid() -> u32;
            static fn GetLastErrorInfo() -> crate::GlobalNamespace::Interop_ErrorInfo;
            static fn GetNonCryptographicallySecureRandomBytes(buffer: __il::Gc<__il::Il2CppObject>, length: i32);
            static fn GetReadDirRBufferSize() -> i32;
            static fn LChflagsCanSetHiddenFlag() -> i32;
            static fn LStat_ByRefMut1(path: __il::ByRefMut<u8>, output: __il::ByRefMut<crate::GlobalNamespace::Interop_Sys_FileStatus>) -> i32 = "LStat";
            static fn LStat_Il2CppString0(path: __il::Gc<__il::Il2CppString>, output: __il::ByRefMut<crate::GlobalNamespace::Interop_Sys_FileStatus>) -> i32 = "LStat";
            static fn LStat_ReadOnlySpan_1_2(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, output: __il::ByRefMut<crate::GlobalNamespace::Interop_Sys_FileStatus>) -> i32 = "LStat";
            static fn Link(source: __il::Gc<__il::Il2CppString>, link: __il::Gc<__il::Il2CppString>) -> i32;
            static fn MkDir(path: __il::Gc<__il::Il2CppString>, mode: i32) -> i32;
            static fn OpenDir(path: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr;
            static fn ReadDirR(dir: crate::System::IntPtr, buffer: __il::Gc<__il::Il2CppObject>, bufferSize: i32, outputEntry: __il::ByRefMut<crate::GlobalNamespace::Interop_Sys_DirectoryEntry>) -> i32;
            static fn ReadLink_Il2CppArray_i32_0(path: __il::Gc<__il::Il2CppString>, buffer: __il::Gc<__il::Il2CppArray<u8>>, bufferSize: i32) -> i32 = "ReadLink";
            static fn ReadLink_Il2CppString1(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ReadLink";
            static fn Rename(oldPath: __il::Gc<__il::Il2CppString>, newPath: __il::Gc<__il::Il2CppString>) -> i32;
            static fn RmDir(path: __il::Gc<__il::Il2CppString>) -> i32;
            static fn Stat_ByRefMut1(path: __il::ByRefMut<u8>, output: __il::ByRefMut<crate::GlobalNamespace::Interop_Sys_FileStatus>) -> i32 = "Stat";
            static fn Stat_Il2CppString0(path: __il::Gc<__il::Il2CppString>, output: __il::ByRefMut<crate::GlobalNamespace::Interop_Sys_FileStatus>) -> i32 = "Stat";
            static fn Stat_ReadOnlySpan_1_2(path: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, output: __il::ByRefMut<crate::GlobalNamespace::Interop_Sys_FileStatus>) -> i32 = "Stat";
            static fn StrError(platformErrno: i32) -> __il::Gc<__il::Il2CppString>;
            static fn StrErrorR(platformErrno: i32, buffer: __il::Gc<__il::Il2CppObject>, bufferSize: i32) -> __il::Gc<__il::Il2CppObject>;
            static fn Symlink(target: __il::Gc<__il::Il2CppString>, linkPath: __il::Gc<__il::Il2CppString>) -> i32;
            static fn Unlink(pathname: __il::Gc<__il::Il2CppString>) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Interop+Sys+DirectoryEntry")]
cordl_type! {
    #[il2cpp("", "Interop/Sys/DirectoryEntry", feature = "Interop+Sys+DirectoryEntry")]
    struct Interop_Sys_DirectoryEntry {
        fields {
            pub Name: __il::Gc<__il::Il2CppObject>,
            pub NameLength: i32,
            pub InodeType: crate::GlobalNamespace::Interop_Sys_NodeType,
        }
        methods {
            inst fn GetName(buffer: crate::System::Span_1<__il::Il2CppChar>) -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
        }
    }
}
#[cfg(feature = "cordl_class_Interop+Sys+FileStatus")]
cordl_type! {
    #[il2cpp("", "Interop/Sys/FileStatus", feature = "Interop+Sys+FileStatus")]
    struct Interop_Sys_FileStatus {
        fields {
            pub Flags: crate::GlobalNamespace::Interop_Sys_FileStatusFlags,
            pub Mode: i32,
            pub Uid: u32,
            pub Gid: u32,
            pub Size: i64,
            pub ATime: i64,
            pub ATimeNsec: i64,
            pub MTime: i64,
            pub MTimeNsec: i64,
            pub CTime: i64,
            pub CTimeNsec: i64,
            pub BirthTime: i64,
            pub BirthTimeNsec: i64,
            pub Dev: i64,
            pub Ino: i64,
            pub UserFlags: u32,
        }
    }
}
#[cfg(feature = "cordl_class_Interop+Sys+FileStatusFlags")]
cordl_type! {
    #[il2cpp("", "Interop/Sys/FileStatusFlags")]
    enum Interop_Sys_FileStatusFlags: i32 {
        None = 0i32,
        HasBirthTime = 1i32,
    }
}
#[cfg(feature = "cordl_class_Interop+Sys+NodeType")]
cordl_type! {
    #[il2cpp("", "Interop/Sys/NodeType")]
    enum Interop_Sys_NodeType: i32 {
        DT_UNKNOWN = 0i32,
        DT_FIFO = 1i32,
        DT_CHR = 2i32,
        DT_DIR = 4i32,
        DT_BLK = 6i32,
        DT_REG = 8i32,
        DT_LNK = 10i32,
        DT_SOCK = 12i32,
        DT_WHT = 14i32,
    }
}
#[cfg(feature = "cordl_class_Interop+Sys+Permissions")]
cordl_type! {
    #[il2cpp("", "Interop/Sys/Permissions")]
    enum Interop_Sys_Permissions: i32 {
        S_IXOTH = 1i32,
        S_IWOTH = 2i32,
        S_IROTH = 4i32,
        S_IRWXO = 7i32,
        S_IXGRP = 8i32,
        S_IWGRP = 16i32,
        S_IRGRP = 32i32,
        S_IRWXG = 56i32,
        S_IXUSR = 64i32,
        S_IWUSR = 128i32,
        S_IRUSR = 256i32,
        S_IRWXU = 448i32,
        Mask = 511i32,
    }
}
