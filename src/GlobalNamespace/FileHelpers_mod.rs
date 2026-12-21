use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FileHelpers")]
cordl_type! {
    #[il2cpp("", "FileHelpers", feature = "FileHelpers")]
    class FileHelpers: __il::Il2CppObject {
        consts {
            kProtocolInfix: &'static str = "://";
        }
        methods {
            static fn GetEscapedURLForFilePath(filePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetFileNamesFromFilePaths(filePaths: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetFilePaths(directoryPath: __il::Gc<__il::Il2CppString>, extensions: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn GetUniqueDirectoryNameByAppendingNumber(dirName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn PathIsUrl(filePath: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
