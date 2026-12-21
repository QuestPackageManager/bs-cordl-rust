use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonBoolean")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonBoolean", feature = "Newtonsoft+Json+Bson+BsonBoolean")]
    class BsonBoolean: crate::Newtonsoft::Json::Bson::BsonValue {
        methods {
            ctor fn New(value: bool);
            inst fn _ctor(value: bool) = ".ctor";
        }
    }
}
