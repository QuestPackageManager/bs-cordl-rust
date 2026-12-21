use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonStringContract")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonStringContract", feature = "Newtonsoft+Json+Serialization+JsonStringContract")]
    class JsonStringContract: crate::Newtonsoft::Json::Serialization::JsonPrimitiveContract {
        methods {
            ctor fn New(underlyingType: __il::Gc<crate::System::Type>);
            inst fn _ctor(underlyingType: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
