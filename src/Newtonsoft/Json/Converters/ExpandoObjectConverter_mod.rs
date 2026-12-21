use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+ExpandoObjectConverter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "ExpandoObjectConverter", feature = "Newtonsoft+Json+Converters+ExpandoObjectConverter")]
    class ExpandoObjectConverter: crate::Newtonsoft::Json::JsonConverter {
        methods {
            virtual(6) fn CanConvert(objectType: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New();
            virtual(5) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadList(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadObject(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadValue(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_CanWrite() -> bool;
        }
    }
}
