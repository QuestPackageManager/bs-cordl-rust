use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonContainerContract")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonContainerContract", feature = "Newtonsoft+Json+Serialization+JsonContainerContract")]
    class JsonContainerContract: crate::Newtonsoft::Json::Serialization::JsonContract {
        fields {
            pub _itemContract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>,
            pub _finalItemContract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>,
            pub _ItemConverter_k__BackingField: __il::Gc<crate::Newtonsoft::Json::JsonConverter>,
            pub _ItemIsReference_k__BackingField: crate::System::Nullable_1<bool>,
            pub _ItemReferenceLoopHandling_k__BackingField: crate::System::Nullable_1<crate::Newtonsoft::Json::ReferenceLoopHandling>,
            pub _ItemTypeNameHandling_k__BackingField: crate::System::Nullable_1<crate::Newtonsoft::Json::TypeNameHandling>,
        }
        methods {
            ctor fn New(underlyingType: __il::Gc<crate::System::Type>);
            inst fn _ctor(underlyingType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_FinalItemContract() -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>;
            inst fn get_ItemContract() -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>;
            inst fn get_ItemConverter() -> __il::Gc<crate::Newtonsoft::Json::JsonConverter>;
            inst fn get_ItemIsReference() -> crate::System::Nullable_1<bool>;
            inst fn get_ItemReferenceLoopHandling() -> crate::System::Nullable_1<crate::Newtonsoft::Json::ReferenceLoopHandling>;
            inst fn get_ItemTypeNameHandling() -> crate::System::Nullable_1<crate::Newtonsoft::Json::TypeNameHandling>;
            inst fn set_ItemContract(value: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>);
            inst fn set_ItemConverter(value: __il::Gc<crate::Newtonsoft::Json::JsonConverter>);
            inst fn set_ItemIsReference(value: crate::System::Nullable_1<bool>);
            inst fn set_ItemReferenceLoopHandling(value: crate::System::Nullable_1<crate::Newtonsoft::Json::ReferenceLoopHandling>);
            inst fn set_ItemTypeNameHandling(value: crate::System::Nullable_1<crate::Newtonsoft::Json::TypeNameHandling>);
        }
    }
}
