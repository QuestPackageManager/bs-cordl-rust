use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonArrayContract")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonArrayContract", feature = "Newtonsoft+Json+Serialization+JsonArrayContract")]
    class JsonArrayContract: crate::Newtonsoft::Json::Serialization::JsonContainerContract {
        fields {
            pub _CollectionItemType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _IsMultidimensionalArray_k__BackingField: bool,
            pub _genericCollectionDefinitionType: __il::Gc<crate::System::Type>,
            pub _genericWrapperType: __il::Gc<crate::System::Type>,
            pub _genericWrapperCreator: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>,
            pub _genericTemporaryCollectionCreator: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppObject>>>,
            pub _IsArray_k__BackingField: bool,
            pub _ShouldCreateWrapper_k__BackingField: bool,
            pub _CanDeserialize_k__BackingField: bool,
            pub _parameterizedConstructor: __il::Gc<crate::System::Reflection::ConstructorInfo>,
            pub _parameterizedCreator: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>,
            pub _overrideCreator: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>,
            pub _HasParameterizedCreator_k__BackingField: bool,
        }
        methods {
            inst fn CreateTemporaryCollection() -> __il::Gc<crate::System::Collections::IList>;
            inst fn CreateWrapper(list: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Utilities::IWrappedCollection>;
            ctor fn New(underlyingType: __il::Gc<crate::System::Type>);
            inst fn StoreFSharpListCreatorIfNecessary(underlyingType: __il::Gc<crate::System::Type>);
            inst fn _ctor(underlyingType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_CanDeserialize() -> bool;
            inst fn get_CollectionItemType() -> __il::Gc<crate::System::Type>;
            inst fn get_HasParameterizedCreator() -> bool;
            inst fn get_HasParameterizedCreatorInternal() -> bool;
            inst fn get_IsArray() -> bool;
            inst fn get_IsMultidimensionalArray() -> bool;
            inst fn get_OverrideCreator() -> __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_ParameterizedCreator() -> __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_ShouldCreateWrapper() -> bool;
            inst fn set_CanDeserialize(value: bool);
            inst fn set_HasParameterizedCreator(value: bool);
            inst fn set_OverrideCreator(value: __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>);
        }
    }
}
