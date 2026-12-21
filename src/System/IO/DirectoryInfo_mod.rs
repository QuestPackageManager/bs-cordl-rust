use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+DirectoryInfo")]
cordl_type! {
    #[il2cpp("System.IO", "DirectoryInfo", feature = "System+IO+DirectoryInfo")]
    class DirectoryInfo: crate::System::IO::FileSystemInfo {
        methods {
            inst fn Init(originalPath: __il::Gc<__il::Il2CppString>, fullPath: __il::Gc<__il::Il2CppString>, fileName: __il::Gc<__il::Il2CppString>, isNormalized: bool);
            ctor fn New_Il2CppString0(path: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString_Il2CppString__cordl_bool1(originalPath: __il::Gc<__il::Il2CppString>, fullPath: __il::Gc<__il::Il2CppString>, fileName: __il::Gc<__il::Il2CppString>, isNormalized: bool);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_Il2CppString0(path: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_Il2CppString__cordl_bool1(originalPath: __il::Gc<__il::Il2CppString>, fullPath: __il::Gc<__il::Il2CppString>, fileName: __il::Gc<__il::Il2CppString>, isNormalized: bool) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
