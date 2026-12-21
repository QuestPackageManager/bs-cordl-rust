use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonPrimitiveContract")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonPrimitiveContract", feature = "Newtonsoft+Json+Serialization+JsonPrimitiveContract")]
    class JsonPrimitiveContract: crate::Newtonsoft::Json::Serialization::JsonContract, fields_at = 0x8c {
        fields {
            pub _TypeCode_k__BackingField: crate::Newtonsoft::Json::Utilities::PrimitiveTypeCode,
        }
        methods {
            ctor fn New(underlyingType: __il::Gc<crate::System::Type>);
            inst fn _ctor(underlyingType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_TypeCode() -> crate::Newtonsoft::Json::Utilities::PrimitiveTypeCode;
            inst fn set_TypeCode(value: crate::Newtonsoft::Json::Utilities::PrimitiveTypeCode);
        }
    }
}
