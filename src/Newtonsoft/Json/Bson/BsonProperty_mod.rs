use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonProperty")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonProperty", feature = "Newtonsoft+Json+Bson+BsonProperty")]
    class BsonProperty: __il::Il2CppObject {
        fields {
            pub _Name_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Bson::BsonString>,
            pub _Value_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Name() -> __il::Gc<crate::Newtonsoft::Json::Bson::BsonString>;
            inst fn get_Value() -> __il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>;
            inst fn set_Name(value: __il::Gc<crate::Newtonsoft::Json::Bson::BsonString>);
            inst fn set_Value(value: __il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>);
        }
    }
}
