use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonValue")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonValue", feature = "Newtonsoft+Json+Bson+BsonValue")]
    class BsonValue: crate::Newtonsoft::Json::Bson::BsonToken {
        fields {
            pub _value: __il::Gc<__il::Il2CppObject>,
            pub _type: crate::Newtonsoft::Json::Bson::BsonType,
        }
        methods {
            ctor fn New(value: __il::Gc<__il::Il2CppObject>, _cordl_type: crate::Newtonsoft::Json::Bson::BsonType);
            inst fn _ctor(value: __il::Gc<__il::Il2CppObject>, _cordl_type: crate::Newtonsoft::Json::Bson::BsonType) = ".ctor";
            virtual(4) fn get_Type() -> crate::Newtonsoft::Json::Bson::BsonType;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
