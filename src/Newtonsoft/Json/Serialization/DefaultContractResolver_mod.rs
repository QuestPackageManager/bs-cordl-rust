use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+DefaultContractResolver")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "DefaultContractResolver", feature = "Newtonsoft+Json+Serialization+DefaultContractResolver")]
    class DefaultContractResolver: __il::Il2CppObject {
        implements {
            crate::Newtonsoft::Json::Serialization::IContractResolver,
        }
        fields {
            pub _nameTable: __il::Gc<crate::Newtonsoft::Json::DefaultJsonNameTable>,
            pub _contractCache: __il::Gc<crate::Newtonsoft::Json::Utilities::ThreadSafeStore_2<__il::Gc<crate::System::Type>, __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>>>,
            pub _DefaultMembersSearchFlags_k__BackingField: crate::System::Reflection::BindingFlags,
            pub _SerializeCompilerGeneratedMembers_k__BackingField: bool,
            pub _IgnoreSerializableInterface_k__BackingField: bool,
            pub _IgnoreSerializableAttribute_k__BackingField: bool,
            pub _IgnoreIsSpecifiedMembers_k__BackingField: bool,
            pub _IgnoreShouldSerializeMembers_k__BackingField: bool,
            pub _NamingStrategy_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>,
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+Serialization+DefaultContractResolver+EnumerableDictionaryWrapper_2")]
            pub EnumerableDictionaryWrapper_2<TEnumeratorKey, TEnumeratorValue> = crate::Newtonsoft::Json::Serialization::DefaultContractResolver_EnumerableDictionaryWrapper_2<TEnumeratorKey, TEnumeratorValue>;
        }
        methods {
            static fn CanConvertToString(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            virtual(12) fn CreateArrayContract(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonArrayContract>;
            virtual(8) fn CreateConstructorParameters(constructor: __il::Gc<crate::System::Reflection::ConstructorInfo>, memberProperties: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonPropertyCollection>) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>>>;
            virtual(18) fn CreateContract(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>;
            virtual(11) fn CreateDictionaryContract(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonDictionaryContract>;
            virtual(16) fn CreateDynamicContract(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonDynamicContract>;
            virtual(15) fn CreateISerializableContract(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonISerializableContract>;
            virtual(14) fn CreateLinqContract(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonLinqContract>;
            virtual(21) fn CreateMemberValueProvider(member: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::IValueProvider>;
            virtual(7) fn CreateObjectContract(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonObjectContract>;
            virtual(13) fn CreatePrimitiveContract(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonPrimitiveContract>;
            virtual(19) fn CreateProperties(_cordl_type: __il::Gc<crate::System::Type>, memberSerialization: crate::Newtonsoft::Json::MemberSerialization) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>>>;
            virtual(22) fn CreateProperty(member: __il::Gc<crate::System::Reflection::MemberInfo>, memberSerialization: crate::Newtonsoft::Json::MemberSerialization) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>;
            virtual(9) fn CreatePropertyFromConstructorParameter(matchingMemberProperty: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, parameterInfo: __il::Gc<crate::System::Reflection::ParameterInfo>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>;
            inst fn CreateShouldSerializeTest(member: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Predicate_1<__il::Gc<__il::Il2CppObject>>>;
            virtual(17) fn CreateStringContract(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonStringContract>;
            static fn FilterMembers(member: __il::Gc<crate::System::Reflection::MemberInfo>) -> bool;
            inst fn GetAttributeConstructor(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::ConstructorInfo>;
            inst fn GetCallbackMethodsForType(_cordl_type: __il::Gc<crate::System::Type>, onSerializing: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Serialization::SerializationCallback>>>>, onSerialized: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Serialization::SerializationCallback>>>>, onDeserializing: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Serialization::SerializationCallback>>>>, onDeserialized: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Serialization::SerializationCallback>>>>, onError: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Serialization::SerializationErrorCallback>>>>);
            inst fn GetClassHierarchyForType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>;
            static fn GetClrTypeFullName(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetDefaultCreator(createdType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn GetExtensionDataMemberForType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::MemberInfo>;
            inst fn GetImmutableConstructor(objectType: __il::Gc<crate::System::Type>, memberProperties: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonPropertyCollection>) -> __il::Gc<crate::System::Reflection::ConstructorInfo>;
            virtual(20) fn GetNameTable() -> __il::Gc<crate::Newtonsoft::Json::DefaultJsonNameTable>;
            inst fn GetParameterizedConstructor(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::ConstructorInfo>;
            inst fn GetResolvedPropertyName(propertyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn GetSerializableMembers(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Reflection::MemberInfo>>>;
            inst fn InitializeContract(contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>);
            static fn IsConcurrentOrObservableCollection(t: __il::Gc<crate::System::Type>) -> bool;
            static fn IsIConvertible(t: __il::Gc<crate::System::Type>) -> bool;
            static fn IsJsonPrimitiveType(t: __il::Gc<crate::System::Type>) -> bool;
            static fn IsValidCallback(method: __il::Gc<crate::System::Reflection::MethodInfo>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>, attributeType: __il::Gc<crate::System::Type>, currentCallback: __il::Gc<crate::System::Reflection::MethodInfo>, prevAttributeType: __il::ByRefMut<__il::Gc<crate::System::Type>>) -> bool;
            inst fn MatchProperty(properties: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonPropertyCollection>, name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>;
            ctor fn New();
            inst fn ResolveCallbackMethods(contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>, t: __il::Gc<crate::System::Type>);
            virtual(5) fn ResolveContract(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>;
            virtual(10) fn ResolveContractConverter(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::JsonConverter>;
            virtual(25) fn ResolveDictionaryKey(dictionaryKey: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(24) fn ResolveExtensionDataName(extensionDataName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(23) fn ResolvePropertyName(propertyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn SetExtensionDataDelegates(contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonObjectContract>, member: __il::Gc<crate::System::Reflection::MemberInfo>);
            inst fn SetIsSpecifiedActions(property: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, member: __il::Gc<crate::System::Reflection::MemberInfo>, allowNonPublicAccess: bool);
            inst fn SetPropertySettingsFromAttributes(property: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>, attributeProvider: __il::Gc<__il::Il2CppObject>, name: __il::Gc<__il::Il2CppString>, declaringType: __il::Gc<crate::System::Type>, memberSerialization: crate::Newtonsoft::Json::MemberSerialization, allowNonPublicAccess: __il::ByRefMut<bool>);
            inst fn ShouldSerializeEntityMember(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> bool;
            static fn ShouldSkipDeserialized(t: __il::Gc<crate::System::Type>) -> bool;
            static fn ShouldSkipSerializing(t: __il::Gc<crate::System::Type>) -> bool;
            static fn ThrowUnableToSerializeError(o: __il::Gc<__il::Il2CppObject>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor() = ".ctor";
            inst fn get_DefaultMembersSearchFlags() -> crate::System::Reflection::BindingFlags;
            inst fn get_DynamicCodeGeneration() -> bool;
            inst fn get_IgnoreIsSpecifiedMembers() -> bool;
            inst fn get_IgnoreSerializableAttribute() -> bool;
            inst fn get_IgnoreSerializableInterface() -> bool;
            inst fn get_IgnoreShouldSerializeMembers() -> bool;
            static fn get_Instance() -> __il::Gc<crate::Newtonsoft::Json::Serialization::IContractResolver>;
            inst fn get_NamingStrategy() -> __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>;
            inst fn get_SerializeCompilerGeneratedMembers() -> bool;
            inst fn set_DefaultMembersSearchFlags(value: crate::System::Reflection::BindingFlags);
            inst fn set_IgnoreIsSpecifiedMembers(value: bool);
            inst fn set_IgnoreSerializableAttribute(value: bool);
            inst fn set_IgnoreSerializableInterface(value: bool);
            inst fn set_IgnoreShouldSerializeMembers(value: bool);
            inst fn set_NamingStrategy(value: __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>);
            inst fn set_SerializeCompilerGeneratedMembers(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_Newtonsoft+Json+Serialization+DefaultContractResolver+EnumerableDictionaryWrapper_2"
)]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "DefaultContractResolver/EnumerableDictionaryWrapper`2", feature = "Newtonsoft+Json+Serialization+DefaultContractResolver+EnumerableDictionaryWrapper_2")]
    class DefaultContractResolver_EnumerableDictionaryWrapper_2<TEnumeratorKey, TEnumeratorValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _e: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TEnumeratorKey, TEnumeratorValue>>>,
        }
        methods {
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>>;
            ctor fn New(e: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TEnumeratorKey, TEnumeratorValue>>>);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(e: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TEnumeratorKey, TEnumeratorValue>>>) = ".ctor";
        }
    }
}
