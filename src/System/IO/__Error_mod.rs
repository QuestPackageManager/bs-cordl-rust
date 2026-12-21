use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+__Error")]
cordl_type! {
    #[il2cpp("System.IO", "__Error", feature = "System+IO+__Error")]
    class __Error: __il::Il2CppObject {
        methods {
            static fn EndOfFile();
            static fn FileNotOpen();
            static fn GetDisplayablePath(path: __il::Gc<__il::Il2CppString>, isInvalidPath: bool) -> __il::Gc<__il::Il2CppString>;
            static fn ReaderClosed();
            static fn WinIOError(errorCode: i32, maybeFullPath: __il::Gc<__il::Il2CppString>);
            static fn WriterClosed();
        }
    }
}
