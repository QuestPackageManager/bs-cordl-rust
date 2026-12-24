use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonConverter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonConverter", feature = "Newtonsoft+Json+JsonConverter")]
    class JsonConverter: __il::Il2CppObject, contract = JsonConverter_Methods {
        methods {
            abstract(6) fn CanConvert(objectType: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New();
            abstract(5) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject>;
            abstract(4) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_CanRead() -> bool;
            virtual(8) fn get_CanWrite() -> bool;
        }
    }
}
