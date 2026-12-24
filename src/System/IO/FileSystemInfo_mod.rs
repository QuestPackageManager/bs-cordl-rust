use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+FileSystemInfo")]
cordl_type! {
    #[il2cpp("System.IO", "FileSystemInfo", feature = "System+IO+FileSystemInfo")]
    class FileSystemInfo: crate::System::MarshalByRefObject, contract = FileSystemInfo_Methods {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _fileStatus: crate::System::IO::FileStatus,
            pub FullPath: __il::Gc<__il::Il2CppString>,
            pub OriginalPath: __il::Gc<__il::Il2CppString>,
            pub _name: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(7) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            static fn ThrowNotFound(path: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Attributes() -> crate::System::IO::FileAttributes;
            virtual(10) fn get_Exists() -> bool;
            inst fn get_ExistsCore() -> bool;
            virtual(8) fn get_FullName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_LastWriteTime() -> crate::System::DateTime;
            inst fn get_LastWriteTimeCore() -> crate::System::DateTimeOffset;
            inst fn get_LastWriteTimeUtc() -> crate::System::DateTime;
            inst fn get_LengthCore() -> i64;
            virtual(9) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NormalizedPath() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
