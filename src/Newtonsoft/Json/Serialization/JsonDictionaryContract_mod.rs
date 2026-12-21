use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonDictionaryContract")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonDictionaryContract", feature = "Newtonsoft+Json+Serialization+JsonDictionaryContract")]
    class JsonDictionaryContract: crate::Newtonsoft::Json::Serialization::JsonContainerContract {
        fields {
            pub _DictionaryKeyResolver_k__BackingField: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub _DictionaryKeyType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _DictionaryValueType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _KeyContract_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>,
            pub _genericCollectionDefinitionType: __il::Gc<crate::System::Type>,
            pub _genericWrapperType: __il::Gc<crate::System::Type>,
            pub _genericWrapperCreator: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>,
            pub _genericTemporaryDictionaryCreator: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppObject>>>,
            pub _ShouldCreateWrapper_k__BackingField: bool,
            pub _parameterizedConstructor: __il::Gc<crate::System::Reflection::ConstructorInfo>,
            pub _overrideCreator: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>,
            pub _parameterizedCreator: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>,
            pub _HasParameterizedCreator_k__BackingField: bool,
        }
        methods {
            inst fn CreateTemporaryDictionary() -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn CreateWrapper(dictionary: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Utilities::IWrappedDictionary>;
            ctor fn New(underlyingType: __il::Gc<crate::System::Type>);
            inst fn _ctor(underlyingType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_DictionaryKeyResolver() -> __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            inst fn get_DictionaryKeyType() -> __il::Gc<crate::System::Type>;
            inst fn get_DictionaryValueType() -> __il::Gc<crate::System::Type>;
            inst fn get_HasParameterizedCreator() -> bool;
            inst fn get_HasParameterizedCreatorInternal() -> bool;
            inst fn get_KeyContract() -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>;
            inst fn get_OverrideCreator() -> __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_ParameterizedCreator() -> __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_ShouldCreateWrapper() -> bool;
            inst fn set_DictionaryKeyResolver(value: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn set_HasParameterizedCreator(value: bool);
            inst fn set_KeyContract(value: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>);
            inst fn set_OverrideCreator(value: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>);
        }
    }
}
