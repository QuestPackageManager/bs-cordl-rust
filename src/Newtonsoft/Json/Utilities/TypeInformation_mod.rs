use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+TypeInformation")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "TypeInformation", feature = "Newtonsoft+Json+Utilities+TypeInformation")]
    class TypeInformation: __il::Il2CppObject {
        fields {
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
            pub _TypeCode_k__BackingField: crate::Newtonsoft::Json::Utilities::PrimitiveTypeCode,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, typeCode: crate::Newtonsoft::Json::Utilities::PrimitiveTypeCode);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, typeCode: crate::Newtonsoft::Json::Utilities::PrimitiveTypeCode) = ".ctor";
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
            inst fn get_TypeCode() -> crate::Newtonsoft::Json::Utilities::PrimitiveTypeCode;
        }
    }
}
