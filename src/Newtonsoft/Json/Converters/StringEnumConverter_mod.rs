use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+StringEnumConverter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "StringEnumConverter", feature = "Newtonsoft+Json+Converters+StringEnumConverter")]
    class StringEnumConverter: crate::Newtonsoft::Json::JsonConverter {
        fields {
            pub _NamingStrategy_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>,
            pub _AllowIntegerValues_k__BackingField: bool,
        }
        methods {
            virtual(6) fn CanConvert(objectType: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New_0();
            ctor fn New_NamingStrategy__cordl_bool2(namingStrategy: __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>, allowIntegerValues: bool);
            ctor fn New_Type3(namingStrategyType: __il::Gc<crate::System::Type>);
            ctor fn New_Type_Il2CppArray4(namingStrategyType: __il::Gc<crate::System::Type>, namingStrategyParameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New_Type_Il2CppArray__cordl_bool5(namingStrategyType: __il::Gc<crate::System::Type>, namingStrategyParameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, allowIntegerValues: bool);
            ctor fn New__cordl_bool1(camelCaseText: bool);
            virtual(5) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_NamingStrategy__cordl_bool2(namingStrategy: __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>, allowIntegerValues: bool) = ".ctor";
            inst fn _ctor_Type3(namingStrategyType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn _ctor_Type_Il2CppArray4(namingStrategyType: __il::Gc<crate::System::Type>, namingStrategyParameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn _ctor_Type_Il2CppArray__cordl_bool5(namingStrategyType: __il::Gc<crate::System::Type>, namingStrategyParameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, allowIntegerValues: bool) = ".ctor";
            inst fn _ctor__cordl_bool1(camelCaseText: bool) = ".ctor";
            inst fn get_AllowIntegerValues() -> bool;
            inst fn get_CamelCaseText() -> bool;
            inst fn get_NamingStrategy() -> __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>;
            inst fn set_AllowIntegerValues(value: bool);
            inst fn set_CamelCaseText(value: bool);
            inst fn set_NamingStrategy(value: __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>);
        }
    }
}
