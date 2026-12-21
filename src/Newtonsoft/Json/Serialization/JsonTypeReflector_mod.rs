use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonTypeReflector")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonTypeReflector", feature = "Newtonsoft+Json+Serialization+JsonTypeReflector")]
    class JsonTypeReflector: __il::Il2CppObject {
        consts {
            ArrayValuesPropertyName: &'static str = "$values";
            ConcurrentDictionaryTypeName: &'static str = "System.Collections.Concurrent.ConcurrentDictionary`2";
            IdPropertyName: &'static str = "$id";
            RefPropertyName: &'static str = "$ref";
            ShouldSerializePrefix: &'static str = "ShouldSerialize";
            SpecifiedPostfix: &'static str = "Specified";
            TypePropertyName: &'static str = "$type";
            ValuePropertyName: &'static str = "$value";
        }
        methods {
            static fn CanTypeDescriptorConvertString(_cordl_type: __il::Gc<crate::System::Type>, typeConverter: __il::ByRefMut<__il::Gc<crate::System::ComponentModel::TypeConverter>>) -> bool;
            static fn CreateJsonConverterInstance(converterType: __il::Gc<crate::System::Type>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::Newtonsoft::Json::JsonConverter>;
            static fn CreateNamingStrategyInstance(namingStrategyType: __il::Gc<crate::System::Type>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>;
            static fn GetAssociateMetadataTypeFromAttribute(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn GetAssociatedMetadataType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn GetAttribute_Il2CppObject2<T>(provider: __il::Gc<__il::Il2CppObject>) -> T = "GetAttribute";
            static fn GetAttribute_MemberInfo1<T>(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> T = "GetAttribute";
            static fn GetAttribute_Type0<T>(_cordl_type: __il::Gc<crate::System::Type>) -> T = "GetAttribute";
            static fn GetCachedAttribute<T>(attributeProvider: __il::Gc<__il::Il2CppObject>) -> T;
            static fn GetContainerNamingStrategy(containerAttribute: __il::Gc<crate::Newtonsoft::Json::JsonContainerAttribute>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>;
            static fn GetCreator(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, __il::Gc<__il::Il2CppObject>>>;
            static fn GetDataContractAttribute(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContractAttribute>;
            static fn GetDataMemberAttribute(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Runtime::Serialization::DataMemberAttribute>;
            static fn GetJsonConverter(attributeProvider: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::JsonConverter>;
            static fn GetObjectMemberSerialization(objectType: __il::Gc<crate::System::Type>, ignoreSerializableAttribute: bool) -> crate::Newtonsoft::Json::MemberSerialization;
            static fn IsNonSerializable(provider: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn IsSerializable(provider: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn get_DynamicCodeGeneration() -> bool;
            static fn get_FullyTrusted() -> bool;
            static fn get_ReflectionDelegateFactory() -> __il::Gc<crate::Newtonsoft::Json::Utilities::ReflectionDelegateFactory>;
        }
    }
}
