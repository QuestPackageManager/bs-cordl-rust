use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonContainerAttribute")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonContainerAttribute", feature = "Newtonsoft+Json+JsonContainerAttribute")]
    class JsonContainerAttribute: crate::System::Attribute, contract = JsonContainerAttribute_Methods {
        fields {
            pub _Id_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Title_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Description_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _ItemConverterType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _ItemConverterParameters_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _NamingStrategyInstance_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>,
            pub _isReference: crate::System::Nullable_1<bool>,
            pub _itemIsReference: crate::System::Nullable_1<bool>,
            pub _itemReferenceLoopHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::ReferenceLoopHandling>,
            pub _itemTypeNameHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::TypeNameHandling>,
            pub _namingStrategyType: __il::Gc<crate::System::Type>,
            pub _namingStrategyParameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(id: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(id: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Description() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Id() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsReference() -> bool;
            inst fn get_ItemConverterParameters() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_ItemConverterType() -> __il::Gc<crate::System::Type>;
            inst fn get_ItemIsReference() -> bool;
            inst fn get_ItemReferenceLoopHandling() -> crate::Newtonsoft::Json::ReferenceLoopHandling;
            inst fn get_ItemTypeNameHandling() -> crate::Newtonsoft::Json::TypeNameHandling;
            inst fn get_NamingStrategyInstance() -> __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>;
            inst fn get_NamingStrategyParameters() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_NamingStrategyType() -> __il::Gc<crate::System::Type>;
            inst fn get_Title() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Description(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Id(value: __il::Gc<__il::Il2CppString>);
            inst fn set_IsReference(value: bool);
            inst fn set_ItemConverterParameters(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn set_ItemConverterType(value: __il::Gc<crate::System::Type>);
            inst fn set_ItemIsReference(value: bool);
            inst fn set_ItemReferenceLoopHandling(value: crate::Newtonsoft::Json::ReferenceLoopHandling);
            inst fn set_ItemTypeNameHandling(value: crate::Newtonsoft::Json::TypeNameHandling);
            inst fn set_NamingStrategyInstance(value: __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>);
            inst fn set_NamingStrategyParameters(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn set_NamingStrategyType(value: __il::Gc<crate::System::Type>);
            inst fn set_Title(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
