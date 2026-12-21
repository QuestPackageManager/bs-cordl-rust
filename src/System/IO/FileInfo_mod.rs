use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+FileInfo")]
cordl_type! {
    #[il2cpp("System.IO", "FileInfo", feature = "System+IO+FileInfo")]
    class FileInfo: crate::System::IO::FileSystemInfo {
        methods {
            inst fn AppendText() -> __il::Gc<crate::System::IO::StreamWriter>;
            inst fn CreateText() -> __il::Gc<crate::System::IO::StreamWriter>;
            ctor fn New_0();
            ctor fn New_Il2CppString1(fileName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString_Il2CppString__cordl_bool2(originalPath: __il::Gc<__il::Il2CppString>, fullPath: __il::Gc<__il::Il2CppString>, fileName: __il::Gc<__il::Il2CppString>, isNormalized: bool);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OpenRead() -> __il::Gc<crate::System::IO::FileStream>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(fileName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_Il2CppString__cordl_bool2(originalPath: __il::Gc<__il::Il2CppString>, fullPath: __il::Gc<__il::Il2CppString>, fileName: __il::Gc<__il::Il2CppString>, isNormalized: bool) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Length() -> i64;
            virtual(9) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
