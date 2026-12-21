use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonPropertyAttribute")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonPropertyAttribute", feature = "Newtonsoft+Json+JsonPropertyAttribute")]
    class JsonPropertyAttribute: crate::System::Attribute {
        fields {
            pub _nullValueHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::NullValueHandling>,
            pub _defaultValueHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::DefaultValueHandling>,
            pub _referenceLoopHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::ReferenceLoopHandling>,
            pub _objectCreationHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::ObjectCreationHandling>,
            pub _typeNameHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::TypeNameHandling>,
            pub _isReference: crate::System::Nullable_1<bool>,
            pub _order: crate::System::Nullable_1<i32>,
            pub _required: crate::System::Nullable_1<crate::Newtonsoft::Json::Required>,
            pub _itemIsReference: crate::System::Nullable_1<bool>,
            pub _itemReferenceLoopHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::ReferenceLoopHandling>,
            pub _itemTypeNameHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::TypeNameHandling>,
            pub _ItemConverterType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _ItemConverterParameters_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _NamingStrategyType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _NamingStrategyParameters_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _PropertyName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(propertyName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(propertyName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_DefaultValueHandling() -> crate::Newtonsoft::Json::DefaultValueHandling;
            inst fn get_IsReference() -> bool;
            inst fn get_ItemConverterParameters() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_ItemConverterType() -> __il::Gc<crate::System::Type>;
            inst fn get_ItemIsReference() -> bool;
            inst fn get_ItemReferenceLoopHandling() -> crate::Newtonsoft::Json::ReferenceLoopHandling;
            inst fn get_ItemTypeNameHandling() -> crate::Newtonsoft::Json::TypeNameHandling;
            inst fn get_NamingStrategyParameters() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_NamingStrategyType() -> __il::Gc<crate::System::Type>;
            inst fn get_NullValueHandling() -> crate::Newtonsoft::Json::NullValueHandling;
            inst fn get_ObjectCreationHandling() -> crate::Newtonsoft::Json::ObjectCreationHandling;
            inst fn get_Order() -> i32;
            inst fn get_PropertyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ReferenceLoopHandling() -> crate::Newtonsoft::Json::ReferenceLoopHandling;
            inst fn get_Required() -> crate::Newtonsoft::Json::Required;
            inst fn get_TypeNameHandling() -> crate::Newtonsoft::Json::TypeNameHandling;
            inst fn set_DefaultValueHandling(value: crate::Newtonsoft::Json::DefaultValueHandling);
            inst fn set_IsReference(value: bool);
            inst fn set_ItemConverterParameters(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn set_ItemConverterType(value: __il::Gc<crate::System::Type>);
            inst fn set_ItemIsReference(value: bool);
            inst fn set_ItemReferenceLoopHandling(value: crate::Newtonsoft::Json::ReferenceLoopHandling);
            inst fn set_ItemTypeNameHandling(value: crate::Newtonsoft::Json::TypeNameHandling);
            inst fn set_NamingStrategyParameters(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn set_NamingStrategyType(value: __il::Gc<crate::System::Type>);
            inst fn set_NullValueHandling(value: crate::Newtonsoft::Json::NullValueHandling);
            inst fn set_ObjectCreationHandling(value: crate::Newtonsoft::Json::ObjectCreationHandling);
            inst fn set_Order(value: i32);
            inst fn set_PropertyName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ReferenceLoopHandling(value: crate::Newtonsoft::Json::ReferenceLoopHandling);
            inst fn set_Required(value: crate::Newtonsoft::Json::Required);
            inst fn set_TypeNameHandling(value: crate::Newtonsoft::Json::TypeNameHandling);
        }
    }
}
