use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+UnixDateTimeConverter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "UnixDateTimeConverter", feature = "Newtonsoft+Json+Converters+UnixDateTimeConverter")]
    class UnixDateTimeConverter: crate::Newtonsoft::Json::Converters::DateTimeConverterBase {
        fields {
            pub _AllowPreEpoch_k__BackingField: bool,
        }
        methods {
            ctor fn New_0();
            ctor fn New__cordl_bool1(allowPreEpoch: bool);
            virtual(5) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool1(allowPreEpoch: bool) = ".ctor";
            inst fn get_AllowPreEpoch() -> bool;
            inst fn set_AllowPreEpoch(value: bool);
        }
    }
}
