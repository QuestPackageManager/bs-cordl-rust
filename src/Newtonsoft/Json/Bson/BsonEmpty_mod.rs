use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonEmpty")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonEmpty", feature = "Newtonsoft+Json+Bson+BsonEmpty")]
    class BsonEmpty: crate::Newtonsoft::Json::Bson::BsonToken, fields_at = 0x1c {
        fields {
            pub _Type_k__BackingField: crate::Newtonsoft::Json::Bson::BsonType,
        }
        methods {
            ctor fn New(_cordl_type: crate::Newtonsoft::Json::Bson::BsonType);
            inst fn _ctor(_cordl_type: crate::Newtonsoft::Json::Bson::BsonType) = ".ctor";
            virtual(4) fn get_Type() -> crate::Newtonsoft::Json::Bson::BsonType;
        }
    }
}
