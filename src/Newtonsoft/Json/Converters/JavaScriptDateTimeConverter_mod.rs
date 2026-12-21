use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+JavaScriptDateTimeConverter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "JavaScriptDateTimeConverter", feature = "Newtonsoft+Json+Converters+JavaScriptDateTimeConverter")]
    class JavaScriptDateTimeConverter: crate::Newtonsoft::Json::Converters::DateTimeConverterBase {
        methods {
            ctor fn New();
            virtual(5) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
