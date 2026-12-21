use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonRegex")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonRegex", feature = "Newtonsoft+Json+Bson+BsonRegex")]
    class BsonRegex: crate::Newtonsoft::Json::Bson::BsonToken {
        fields {
            pub _Pattern_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Bson::BsonString>,
            pub _Options_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Bson::BsonString>,
        }
        methods {
            ctor fn New(pattern: __il::Gc<__il::Il2CppString>, options: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(pattern: __il::Gc<__il::Il2CppString>, options: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Options() -> __il::Gc<crate::Newtonsoft::Json::Bson::BsonString>;
            inst fn get_Pattern() -> __il::Gc<crate::Newtonsoft::Json::Bson::BsonString>;
            virtual(4) fn get_Type() -> crate::Newtonsoft::Json::Bson::BsonType;
            inst fn set_Options(value: __il::Gc<crate::Newtonsoft::Json::Bson::BsonString>);
            inst fn set_Pattern(value: __il::Gc<crate::Newtonsoft::Json::Bson::BsonString>);
        }
    }
}
