use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+KeyValuePairConverter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "KeyValuePairConverter", feature = "Newtonsoft+Json+Converters+KeyValuePairConverter")]
    class KeyValuePairConverter: crate::Newtonsoft::Json::JsonConverter {
        consts {
            KeyName: &'static str = "Key";
            ValueName: &'static str = "Value";
        }
        methods {
            virtual(6) fn CanConvert(objectType: __il::Gc<crate::System::Type>) -> bool;
            static fn InitializeReflectionObject(t: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Utilities::ReflectionObject>;
            ctor fn New();
            virtual(5) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
