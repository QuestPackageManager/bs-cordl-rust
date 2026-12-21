use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonArray")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonArray", feature = "Newtonsoft+Json+Bson+BsonArray")]
    class BsonArray: crate::Newtonsoft::Json::Bson::BsonToken {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _children: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>>>,
        }
        methods {
            inst fn Add(token: __il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>>>;
            ctor fn New();
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Type() -> crate::Newtonsoft::Json::Bson::BsonType;
        }
    }
}
