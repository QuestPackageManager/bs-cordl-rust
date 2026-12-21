use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+JsonExtension+JsonFileHandler")]
cordl_type! {
    #[il2cpp("BGLib.JsonExtension", "JsonFileHandler", feature = "BGLib+JsonExtension+JsonFileHandler")]
    class JsonFileHandler: __il::Il2CppObject {
        methods {
            static fn ReadFromFile_Il2CppString0<T>(filePath: __il::Gc<__il::Il2CppString>) -> T = "ReadFromFile";
            static fn ReadFromFile_JsonSerializerSettings1<T>(filePath: __il::Gc<__il::Il2CppString>, settings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>) -> T = "ReadFromFile";
            static fn ReadFromText<T>(textReader: __il::Gc<crate::System::IO::TextReader>, settings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>) -> T;
            static fn WriteCompactWithoutDefault<T>(content: T, filePath: __il::Gc<__il::Il2CppString>);
            static fn WriteIndentedWithDefault<T>(content: T, filePath: __il::Gc<__il::Il2CppString>, indentation: i32);
            static fn WriteToFile<T>(content: T, filePath: __il::Gc<__il::Il2CppString>, settings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>, beforeSerialize: __il::Gc<crate::System::Action_1<__il::Gc<crate::Newtonsoft::Json::JsonTextWriter>>>);
            static fn WriteToText<T>(writer: __il::Gc<crate::System::IO::TextWriter>, content: T, settings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>, beforeSerialize: __il::Gc<crate::System::Action_1<__il::Gc<crate::Newtonsoft::Json::JsonTextWriter>>>);
        }
    }
}
