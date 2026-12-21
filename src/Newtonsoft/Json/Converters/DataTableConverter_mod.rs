use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+DataTableConverter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "DataTableConverter", feature = "Newtonsoft+Json+Converters+DataTableConverter")]
    class DataTableConverter: crate::Newtonsoft::Json::JsonConverter {
        methods {
            virtual(6) fn CanConvert(valueType: __il::Gc<crate::System::Type>) -> bool;
            static fn CreateRow(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, dt: __il::Gc<crate::System::Data::DataTable>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            static fn GetColumnDataType(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<crate::System::Type>;
            ctor fn New();
            virtual(5) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
