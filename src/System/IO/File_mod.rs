use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+File")]
cordl_type! {
    #[il2cpp("System.IO", "File", feature = "System+IO+File")]
    class File: __il::Il2CppObject {
        methods {
            static fn AppendText(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::IO::StreamWriter>;
            static fn Copy(sourceFileName: __il::Gc<__il::Il2CppString>, destFileName: __il::Gc<__il::Il2CppString>, overwrite: bool);
            static fn CreateText(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::IO::StreamWriter>;
            static fn Create_Il2CppString0(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::IO::FileStream> = "Create";
            static fn Create_i32_1(path: __il::Gc<__il::Il2CppString>, bufferSize: i32) -> __il::Gc<crate::System::IO::FileStream> = "Create";
            static fn Delete(path: __il::Gc<__il::Il2CppString>);
            static fn Exists(path: __il::Gc<__il::Il2CppString>) -> bool;
            static fn GetAccessControl_AccessControlSections1(path: __il::Gc<__il::Il2CppString>, includeSections: crate::System::Security::AccessControl::AccessControlSections) -> __il::Gc<crate::System::Security::AccessControl::FileSecurity> = "GetAccessControl";
            static fn GetAccessControl_Il2CppString0(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Security::AccessControl::FileSecurity> = "GetAccessControl";
            static fn GetAttributes(path: __il::Gc<__il::Il2CppString>) -> crate::System::IO::FileAttributes;
            static fn InternalReadAllLines(path: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn InternalReadAllText(path: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>) -> __il::Gc<__il::Il2CppString>;
            static fn InternalWriteAllBytes(path: __il::Gc<__il::Il2CppString>, bytes: __il::Gc<__il::Il2CppArray<u8>>);
            static fn InternalWriteAllLines(writer: __il::Gc<crate::System::IO::TextWriter>, contents: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>);
            static fn Move(sourceFileName: __il::Gc<__il::Il2CppString>, destFileName: __il::Gc<__il::Il2CppString>);
            static fn OpenRead(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::IO::FileStream>;
            static fn OpenText(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::IO::StreamReader>;
            static fn OpenWrite(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::IO::FileStream>;
            static fn Open_FileAccess_FileShare1(path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode, access: crate::System::IO::FileAccess, share: crate::System::IO::FileShare) -> __il::Gc<crate::System::IO::FileStream> = "Open";
            static fn Open_Il2CppString_FileMode0(path: __il::Gc<__il::Il2CppString>, mode: crate::System::IO::FileMode) -> __il::Gc<crate::System::IO::FileStream> = "Open";
            static fn ReadAllBytes(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ReadAllBytesUnknownLength(fs: __il::Gc<crate::System::IO::FileStream>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ReadAllLines(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn ReadAllText(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ReadLines(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            static fn Replace_Il2CppString_Il2CppString_Il2CppString0(sourceFileName: __il::Gc<__il::Il2CppString>, destinationFileName: __il::Gc<__il::Il2CppString>, destinationBackupFileName: __il::Gc<__il::Il2CppString>) = "Replace";
            static fn Replace__cordl_bool1(sourceFileName: __il::Gc<__il::Il2CppString>, destinationFileName: __il::Gc<__il::Il2CppString>, destinationBackupFileName: __il::Gc<__il::Il2CppString>, ignoreMetadataErrors: bool) = "Replace";
            static fn WriteAllBytes(path: __il::Gc<__il::Il2CppString>, bytes: __il::Gc<__il::Il2CppArray<u8>>);
            static fn WriteAllLines_IEnumerable_1_1(path: __il::Gc<__il::Il2CppString>, contents: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) = "WriteAllLines";
            static fn WriteAllLines_Il2CppArray0(path: __il::Gc<__il::Il2CppString>, contents: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = "WriteAllLines";
            static fn WriteAllText_Encoding1(path: __il::Gc<__il::Il2CppString>, contents: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<crate::System::Text::Encoding>) = "WriteAllText";
            static fn WriteAllText_Il2CppString_Il2CppString0(path: __il::Gc<__il::Il2CppString>, contents: __il::Gc<__il::Il2CppString>) = "WriteAllText";
        }
    }
}
