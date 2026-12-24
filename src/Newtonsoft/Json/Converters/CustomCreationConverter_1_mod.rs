use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+CustomCreationConverter_1")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "CustomCreationConverter`1", feature = "Newtonsoft+Json+Converters+CustomCreationConverter_1")]
    class CustomCreationConverter_1<T>: crate::Newtonsoft::Json::JsonConverter, contract = CustomCreationConverter_1_Methods {
        methods {
            virtual(6) fn CanConvert(objectType: __il::Gc<crate::System::Type>) -> bool;
            abstract(9) fn Create(objectType: __il::Gc<crate::System::Type>) -> T;
            ctor fn New();
            virtual(5) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_CanWrite() -> bool;
        }
    }
}
