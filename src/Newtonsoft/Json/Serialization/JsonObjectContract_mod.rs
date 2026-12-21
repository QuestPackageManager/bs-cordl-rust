use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonObjectContract")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonObjectContract", feature = "Newtonsoft+Json+Serialization+JsonObjectContract")]
    class JsonObjectContract: crate::Newtonsoft::Json::Serialization::JsonContainerContract, fields_at = 0xbc {
        fields {
            pub _MemberSerialization_k__BackingField: crate::Newtonsoft::Json::MemberSerialization,
            pub _MissingMemberHandling_k__BackingField: crate::System::Nullable_1<crate::Newtonsoft::Json::MissingMemberHandling>,
            pub _ItemRequired_k__BackingField: crate::System::Nullable_1<crate::Newtonsoft::Json::Required>,
            pub _ItemNullValueHandling_k__BackingField: crate::System::Nullable_1<crate::Newtonsoft::Json::NullValueHandling>,
            pub _Properties_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonPropertyCollection>,
            pub _ExtensionDataSetter_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::ExtensionDataSetter>,
            pub _ExtensionDataGetter_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::ExtensionDataGetter>,
            pub _ExtensionDataNameResolver_k__BackingField: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub ExtensionDataIsJToken: bool,
            pub _hasRequiredOrDefaultValueProperties: crate::System::Nullable_1<bool>,
            pub _overrideCreator: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>,
            pub _parameterizedCreator: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>,
            pub _creatorParameters: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonPropertyCollection>,
            pub _extensionDataValueType: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn GetUninitializedObject() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(underlyingType: __il::Gc<crate::System::Type>);
            inst fn _ctor(underlyingType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_CreatorParameters() -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonPropertyCollection>;
            inst fn get_ExtensionDataGetter() -> __il::Gc<crate::Newtonsoft::Json::Serialization::ExtensionDataGetter>;
            inst fn get_ExtensionDataNameResolver() -> __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            inst fn get_ExtensionDataSetter() -> __il::Gc<crate::Newtonsoft::Json::Serialization::ExtensionDataSetter>;
            inst fn get_ExtensionDataValueType() -> __il::Gc<crate::System::Type>;
            inst fn get_HasRequiredOrDefaultValueProperties() -> bool;
            inst fn get_ItemNullValueHandling() -> crate::System::Nullable_1<crate::Newtonsoft::Json::NullValueHandling>;
            inst fn get_ItemRequired() -> crate::System::Nullable_1<crate::Newtonsoft::Json::Required>;
            inst fn get_MemberSerialization() -> crate::Newtonsoft::Json::MemberSerialization;
            inst fn get_MissingMemberHandling() -> crate::System::Nullable_1<crate::Newtonsoft::Json::MissingMemberHandling>;
            inst fn get_OverrideCreator() -> __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_ParameterizedCreator() -> __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_Properties() -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonPropertyCollection>;
            inst fn set_ExtensionDataGetter(value: __il::Gc<crate::Newtonsoft::Json::Serialization::ExtensionDataGetter>);
            inst fn set_ExtensionDataNameResolver(value: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn set_ExtensionDataSetter(value: __il::Gc<crate::Newtonsoft::Json::Serialization::ExtensionDataSetter>);
            inst fn set_ExtensionDataValueType(value: __il::Gc<crate::System::Type>);
            inst fn set_ItemNullValueHandling(value: crate::System::Nullable_1<crate::Newtonsoft::Json::NullValueHandling>);
            inst fn set_ItemRequired(value: crate::System::Nullable_1<crate::Newtonsoft::Json::Required>);
            inst fn set_MemberSerialization(value: crate::Newtonsoft::Json::MemberSerialization);
            inst fn set_MissingMemberHandling(value: crate::System::Nullable_1<crate::Newtonsoft::Json::MissingMemberHandling>);
            inst fn set_OverrideCreator(value: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn set_ParameterizedCreator(value: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>);
        }
    }
}
