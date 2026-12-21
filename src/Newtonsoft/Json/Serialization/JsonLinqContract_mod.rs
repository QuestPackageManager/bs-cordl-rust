use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonLinqContract")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonLinqContract", feature = "Newtonsoft+Json+Serialization+JsonLinqContract")]
    class JsonLinqContract: crate::Newtonsoft::Json::Serialization::JsonContract {
        methods {
            ctor fn New(underlyingType: __il::Gc<crate::System::Type>);
            inst fn _ctor(underlyingType: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
