use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonConverter_1")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonConverter`1", feature = "Newtonsoft+Json+JsonConverter_1")]
    class JsonConverter_1<T>: crate::Newtonsoft::Json::JsonConverter, contract = JsonConverter_1_Methods {
        methods {
            inst fn CanConvert(objectType: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New();
            inst fn ReadJson_Il2CppObject_JsonSerializer0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject> = "ReadJson";
            abstract(10) fn ReadJson_T__cordl_bool_JsonSerializer1(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: T, hasExistingValue: bool, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> T = "ReadJson";
            inst fn WriteJson_Il2CppObject0(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) = "WriteJson";
            abstract(9) fn WriteJson_T1(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: T, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) = "WriteJson";
            inst fn _ctor() = ".ctor";
        }
    }
}
