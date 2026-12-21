use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+CollectionDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "CollectionDataContract", feature = "System+Runtime+Serialization+CollectionDataContract")]
    class CollectionDataContract: crate::System::Runtime::Serialization::DataContract {
        fields {
            pub collectionItemName: __il::Gc<crate::System::Xml::XmlDictionaryString>,
            pub childElementNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>,
            pub itemContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>,
            pub helper: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract_CollectionDataContractCriticalHelper>,
        }
        types {
            #[cfg(feature = "System+Runtime+Serialization+CollectionDataContract+CollectionDataContractCriticalHelper")]
            pub CollectionDataContractCriticalHelper = crate::System::Runtime::Serialization::CollectionDataContract_CollectionDataContractCriticalHelper;
            #[cfg(feature = "System+Runtime+Serialization+CollectionDataContract+DictionaryEnumerator")]
            pub DictionaryEnumerator = crate::System::Runtime::Serialization::CollectionDataContract_DictionaryEnumerator;
            #[cfg(feature = "System+Runtime+Serialization+CollectionDataContract+GenericDictionaryEnumerator_2")]
            pub GenericDictionaryEnumerator_2<K, V> = crate::System::Runtime::Serialization::CollectionDataContract_GenericDictionaryEnumerator_2<K, V>;
        }
        methods {
            inst fn CheckConstructor();
            virtual(19) fn Equals(other: __il::Gc<__il::Il2CppObject>, checkedContracts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Runtime::Serialization::DataContractPairKey>, __il::Gc<__il::Il2CppObject>>>) -> bool;
            static fn FindCollectionMethodsOnInterface(_cordl_type: __il::Gc<crate::System::Type>, interfaceType: __il::Gc<crate::System::Type>, addMethod: __il::ByRefMut<__il::Gc<crate::System::Reflection::MethodInfo>>, getEnumeratorMethod: __il::ByRefMut<__il::Gc<crate::System::Reflection::MethodInfo>>);
            static fn GetCollectionMethods(_cordl_type: __il::Gc<crate::System::Type>, interfaceType: __il::Gc<crate::System::Type>, addMethodTypeArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, addMethodOnInterface: bool, getEnumeratorMethod: __il::ByRefMut<__il::Gc<crate::System::Reflection::MethodInfo>>, addMethod: __il::ByRefMut<__il::Gc<crate::System::Reflection::MethodInfo>>);
            virtual(2) fn GetHashCode() -> i32;
            static fn GetInvalidCollectionMessage(message: __il::Gc<__il::Il2CppString>, nestedMessage: __il::Gc<__il::Il2CppString>, param: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetReadOnlyCollectionExceptionMessages(_cordl_type: __il::Gc<crate::System::Type>, hasCollectionDataContract: bool, message: __il::Gc<__il::Il2CppString>, param: __il::Gc<__il::Il2CppString>, serializationExceptionMessage: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, deserializationExceptionMessage: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            inst fn GetSharedTypeContract(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            static fn GetTargetMethodWithName(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, interfaceType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(17) fn GetValidContract_1() -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetValidContract";
            virtual(16) fn GetValidContract_SerializationMode0(mode: crate::System::Runtime::Serialization::SerializationMode) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetValidContract";
            static fn HandleIfInvalidCollection(_cordl_type: __il::Gc<crate::System::Type>, tryCreate: bool, hasCollectionDataContract: bool, createContractWithException: bool, message: __il::Gc<__il::Il2CppString>, param: __il::Gc<__il::Il2CppString>, dataContract: __il::ByRefMut<__il::Gc<crate::System::Runtime::Serialization::DataContract>>) -> bool;
            inst fn InitCollectionDataContract(sharedTypeContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>);
            static fn IsArraySegment(t: __il::Gc<crate::System::Type>) -> bool;
            static fn IsCollectionDataContract(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsCollectionHelper(_cordl_type: __il::Gc<crate::System::Type>, itemType: __il::ByRefMut<__il::Gc<crate::System::Type>>, constructorRequired: bool, skipIfReadOnlyContract: bool) -> bool;
            static fn IsCollectionInterface(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsCollectionOrTryCreate(_cordl_type: __il::Gc<crate::System::Type>, tryCreate: bool, dataContract: __il::ByRefMut<__il::Gc<crate::System::Runtime::Serialization::DataContract>>, itemType: __il::ByRefMut<__il::Gc<crate::System::Type>>, constructorRequired: bool, skipIfReadOnlyContract: bool) -> bool;
            static fn IsCollection_ByRefMut1(_cordl_type: __il::Gc<crate::System::Type>, itemType: __il::ByRefMut<__il::Gc<crate::System::Type>>) -> bool = "IsCollection";
            static fn IsCollection_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> bool = "IsCollection";
            static fn IsCollection__cordl_bool__cordl_bool2(_cordl_type: __il::Gc<crate::System::Type>, constructorRequired: bool, skipIfReadOnlyContract: bool) -> bool = "IsCollection";
            static fn IsKnownInterface(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            virtual(18) fn IsValidContract(mode: crate::System::Runtime::Serialization::SerializationMode) -> bool;
            ctor fn New_CollectionKind_Type_MethodInfo_Il2CppString_Il2CppString2(_cordl_type: __il::Gc<crate::System::Type>, kind: crate::System::Runtime::Serialization::CollectionKind, itemType: __il::Gc<crate::System::Type>, getEnumeratorMethod: __il::Gc<crate::System::Reflection::MethodInfo>, serializationExceptionMessage: __il::Gc<__il::Il2CppString>, deserializationExceptionMessage: __il::Gc<__il::Il2CppString>);
            ctor fn New_CollectionKind_Type_MethodInfo_MethodInfo_ConstructorInfo3(_cordl_type: __il::Gc<crate::System::Type>, kind: crate::System::Runtime::Serialization::CollectionKind, itemType: __il::Gc<crate::System::Type>, getEnumeratorMethod: __il::Gc<crate::System::Reflection::MethodInfo>, addMethod: __il::Gc<crate::System::Reflection::MethodInfo>, constructor: __il::Gc<crate::System::Reflection::ConstructorInfo>);
            ctor fn New_CollectionKind_Type_MethodInfo_MethodInfo_ConstructorInfo__cordl_bool4(_cordl_type: __il::Gc<crate::System::Type>, kind: crate::System::Runtime::Serialization::CollectionKind, itemType: __il::Gc<crate::System::Type>, getEnumeratorMethod: __il::Gc<crate::System::Reflection::MethodInfo>, addMethod: __il::Gc<crate::System::Reflection::MethodInfo>, constructor: __il::Gc<crate::System::Reflection::ConstructorInfo>, isConstructorCheckRequired: bool);
            ctor fn New_DataContract1(_cordl_type: __il::Gc<crate::System::Type>, itemContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>);
            ctor fn New_Il2CppString5(_cordl_type: __il::Gc<crate::System::Type>, invalidCollectionInSharedContractMessage: __il::Gc<__il::Il2CppString>);
            ctor fn New_Type0(_cordl_type: __il::Gc<crate::System::Type>);
            virtual(6) fn ReadXmlValue(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ThrowIfInvalid();
            static fn TryCreate(_cordl_type: __il::Gc<crate::System::Type>, dataContract: __il::ByRefMut<__il::Gc<crate::System::Runtime::Serialization::DataContract>>) -> bool;
            static fn TryCreateGetOnlyCollectionDataContract(_cordl_type: __il::Gc<crate::System::Type>, dataContract: __il::ByRefMut<__il::Gc<crate::System::Runtime::Serialization::DataContract>>) -> bool;
            virtual(5) fn WriteXmlValue(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext>);
            inst fn _ctor_CollectionKind_Type_MethodInfo_Il2CppString_Il2CppString2(_cordl_type: __il::Gc<crate::System::Type>, kind: crate::System::Runtime::Serialization::CollectionKind, itemType: __il::Gc<crate::System::Type>, getEnumeratorMethod: __il::Gc<crate::System::Reflection::MethodInfo>, serializationExceptionMessage: __il::Gc<__il::Il2CppString>, deserializationExceptionMessage: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_CollectionKind_Type_MethodInfo_MethodInfo_ConstructorInfo3(_cordl_type: __il::Gc<crate::System::Type>, kind: crate::System::Runtime::Serialization::CollectionKind, itemType: __il::Gc<crate::System::Type>, getEnumeratorMethod: __il::Gc<crate::System::Reflection::MethodInfo>, addMethod: __il::Gc<crate::System::Reflection::MethodInfo>, constructor: __il::Gc<crate::System::Reflection::ConstructorInfo>) = ".ctor";
            inst fn _ctor_CollectionKind_Type_MethodInfo_MethodInfo_ConstructorInfo__cordl_bool4(_cordl_type: __il::Gc<crate::System::Type>, kind: crate::System::Runtime::Serialization::CollectionKind, itemType: __il::Gc<crate::System::Type>, getEnumeratorMethod: __il::Gc<crate::System::Reflection::MethodInfo>, addMethod: __il::Gc<crate::System::Reflection::MethodInfo>, constructor: __il::Gc<crate::System::Reflection::ConstructorInfo>, isConstructorCheckRequired: bool) = ".ctor";
            inst fn _ctor_DataContract1(_cordl_type: __il::Gc<crate::System::Type>, itemContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>) = ".ctor";
            inst fn _ctor_Il2CppString5(_cordl_type: __il::Gc<crate::System::Type>, invalidCollectionInSharedContractMessage: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Type0(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_AddMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_ChildElementNamespace() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            inst fn get_CollectionItemName() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            inst fn get_Constructor() -> __il::Gc<crate::System::Reflection::ConstructorInfo>;
            inst fn get_DeserializationExceptionMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_GetEnumeratorMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_InvalidCollectionInSharedContractMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsConstructorCheckRequired() -> bool;
            inst fn get_IsDictionary() -> bool;
            inst fn get_IsItemTypeNullable() -> bool;
            inst fn get_IsReadOnlyContract() -> bool;
            inst fn get_ItemContract() -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            inst fn get_ItemName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ItemType() -> __il::Gc<crate::System::Type>;
            inst fn get_KeyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Kind() -> crate::System::Runtime::Serialization::CollectionKind;
            virtual(7) fn get_KnownDataContracts() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>;
            static fn get_KnownInterfaces() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            inst fn get_SerializationExceptionMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SharedTypeContract() -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            inst fn get_XmlFormatGetOnlyCollectionReaderDelegate() -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatGetOnlyCollectionReaderDelegate>;
            inst fn get_XmlFormatReaderDelegate() -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatCollectionReaderDelegate>;
            inst fn get_XmlFormatWriterDelegate() -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatCollectionWriterDelegate>;
            inst fn set_IsConstructorCheckRequired(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+CollectionDataContract+CollectionDataContractCriticalHelper"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "CollectionDataContract/CollectionDataContractCriticalHelper", feature = "System+Runtime+Serialization+CollectionDataContract+CollectionDataContractCriticalHelper")]
    class CollectionDataContract_CollectionDataContractCriticalHelper: crate::System::Runtime::Serialization::DataContract_DataContractCriticalHelper {
        fields {
            pub itemType: __il::Gc<crate::System::Type>,
            pub isItemTypeNullable: bool,
            pub kind: crate::System::Runtime::Serialization::CollectionKind,
            pub getEnumeratorMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub addMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub constructor: __il::Gc<crate::System::Reflection::ConstructorInfo>,
            pub serializationExceptionMessage: __il::Gc<__il::Il2CppString>,
            pub deserializationExceptionMessage: __il::Gc<__il::Il2CppString>,
            pub itemContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>,
            pub sharedTypeContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>,
            pub knownDataContracts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>,
            pub isKnownTypeAttributeChecked: bool,
            pub itemName: __il::Gc<__il::Il2CppString>,
            pub itemNameSetExplicit: bool,
            pub collectionItemName: __il::Gc<crate::System::Xml::XmlDictionaryString>,
            pub keyName: __il::Gc<__il::Il2CppString>,
            pub valueName: __il::Gc<__il::Il2CppString>,
            pub childElementNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>,
            pub invalidCollectionInSharedContractMessage: __il::Gc<__il::Il2CppString>,
            pub xmlFormatReaderDelegate: __il::Gc<crate::System::Runtime::Serialization::XmlFormatCollectionReaderDelegate>,
            pub xmlFormatGetOnlyCollectionReaderDelegate: __il::Gc<crate::System::Runtime::Serialization::XmlFormatGetOnlyCollectionReaderDelegate>,
            pub xmlFormatWriterDelegate: __il::Gc<crate::System::Runtime::Serialization::XmlFormatCollectionWriterDelegate>,
            pub isConstructorCheckRequired: bool,
        }
        methods {
            inst fn Init(kind: crate::System::Runtime::Serialization::CollectionKind, itemType: __il::Gc<crate::System::Type>, collectionContractAttribute: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContractAttribute>);
            ctor fn New_CollectionKind_Type_MethodInfo_Il2CppString_Il2CppString2(_cordl_type: __il::Gc<crate::System::Type>, kind: crate::System::Runtime::Serialization::CollectionKind, itemType: __il::Gc<crate::System::Type>, getEnumeratorMethod: __il::Gc<crate::System::Reflection::MethodInfo>, serializationExceptionMessage: __il::Gc<__il::Il2CppString>, deserializationExceptionMessage: __il::Gc<__il::Il2CppString>);
            ctor fn New_CollectionKind_Type_MethodInfo_MethodInfo_ConstructorInfo3(_cordl_type: __il::Gc<crate::System::Type>, kind: crate::System::Runtime::Serialization::CollectionKind, itemType: __il::Gc<crate::System::Type>, getEnumeratorMethod: __il::Gc<crate::System::Reflection::MethodInfo>, addMethod: __il::Gc<crate::System::Reflection::MethodInfo>, constructor: __il::Gc<crate::System::Reflection::ConstructorInfo>);
            ctor fn New_CollectionKind_Type_MethodInfo_MethodInfo_ConstructorInfo__cordl_bool4(_cordl_type: __il::Gc<crate::System::Type>, kind: crate::System::Runtime::Serialization::CollectionKind, itemType: __il::Gc<crate::System::Type>, getEnumeratorMethod: __il::Gc<crate::System::Reflection::MethodInfo>, addMethod: __il::Gc<crate::System::Reflection::MethodInfo>, constructor: __il::Gc<crate::System::Reflection::ConstructorInfo>, isConstructorCheckRequired: bool);
            ctor fn New_DataContract1(_cordl_type: __il::Gc<crate::System::Type>, itemContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>);
            ctor fn New_Il2CppString5(_cordl_type: __il::Gc<crate::System::Type>, invalidCollectionInSharedContractMessage: __il::Gc<__il::Il2CppString>);
            ctor fn New_Type0(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor_CollectionKind_Type_MethodInfo_Il2CppString_Il2CppString2(_cordl_type: __il::Gc<crate::System::Type>, kind: crate::System::Runtime::Serialization::CollectionKind, itemType: __il::Gc<crate::System::Type>, getEnumeratorMethod: __il::Gc<crate::System::Reflection::MethodInfo>, serializationExceptionMessage: __il::Gc<__il::Il2CppString>, deserializationExceptionMessage: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_CollectionKind_Type_MethodInfo_MethodInfo_ConstructorInfo3(_cordl_type: __il::Gc<crate::System::Type>, kind: crate::System::Runtime::Serialization::CollectionKind, itemType: __il::Gc<crate::System::Type>, getEnumeratorMethod: __il::Gc<crate::System::Reflection::MethodInfo>, addMethod: __il::Gc<crate::System::Reflection::MethodInfo>, constructor: __il::Gc<crate::System::Reflection::ConstructorInfo>) = ".ctor";
            inst fn _ctor_CollectionKind_Type_MethodInfo_MethodInfo_ConstructorInfo__cordl_bool4(_cordl_type: __il::Gc<crate::System::Type>, kind: crate::System::Runtime::Serialization::CollectionKind, itemType: __il::Gc<crate::System::Type>, getEnumeratorMethod: __il::Gc<crate::System::Reflection::MethodInfo>, addMethod: __il::Gc<crate::System::Reflection::MethodInfo>, constructor: __il::Gc<crate::System::Reflection::ConstructorInfo>, isConstructorCheckRequired: bool) = ".ctor";
            inst fn _ctor_DataContract1(_cordl_type: __il::Gc<crate::System::Type>, itemContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>) = ".ctor";
            inst fn _ctor_Il2CppString5(_cordl_type: __il::Gc<crate::System::Type>, invalidCollectionInSharedContractMessage: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Type0(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_AddMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_ChildElementNamespace() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            inst fn get_CollectionItemName() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            inst fn get_Constructor() -> __il::Gc<crate::System::Reflection::ConstructorInfo>;
            inst fn get_DeserializationExceptionMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_GetEnumeratorMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_InvalidCollectionInSharedContractMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsConstructorCheckRequired() -> bool;
            inst fn get_IsDictionary() -> bool;
            inst fn get_IsItemTypeNullable() -> bool;
            inst fn get_ItemContract() -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            inst fn get_ItemName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ItemType() -> __il::Gc<crate::System::Type>;
            inst fn get_KeyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Kind() -> crate::System::Runtime::Serialization::CollectionKind;
            virtual(5) fn get_KnownDataContracts() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>;
            static fn get_KnownInterfaces() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            inst fn get_SerializationExceptionMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SharedTypeContract() -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            inst fn get_ValueName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlFormatGetOnlyCollectionReaderDelegate() -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatGetOnlyCollectionReaderDelegate>;
            inst fn get_XmlFormatReaderDelegate() -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatCollectionReaderDelegate>;
            inst fn get_XmlFormatWriterDelegate() -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatCollectionWriterDelegate>;
            inst fn set_ChildElementNamespace(value: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn set_IsConstructorCheckRequired(value: bool);
            inst fn set_SharedTypeContract(value: __il::Gc<crate::System::Runtime::Serialization::DataContract>);
            inst fn set_XmlFormatGetOnlyCollectionReaderDelegate(value: __il::Gc<crate::System::Runtime::Serialization::XmlFormatGetOnlyCollectionReaderDelegate>);
            inst fn set_XmlFormatReaderDelegate(value: __il::Gc<crate::System::Runtime::Serialization::XmlFormatCollectionReaderDelegate>);
            inst fn set_XmlFormatWriterDelegate(value: __il::Gc<crate::System::Runtime::Serialization::XmlFormatCollectionWriterDelegate>);
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+CollectionDataContract+DictionaryEnumerator"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "CollectionDataContract/DictionaryEnumerator", feature = "System+Runtime+Serialization+CollectionDataContract+DictionaryEnumerator")]
    class CollectionDataContract_DictionaryEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::System::Runtime::Serialization::KeyValue_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub enumerator: __il::Gc<crate::System::Collections::IDictionaryEnumerator>,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            ctor fn New(enumerator: __il::Gc<crate::System::Collections::IDictionaryEnumerator>);
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(enumerator: __il::Gc<crate::System::Collections::IDictionaryEnumerator>) = ".ctor";
            inst fn get_Current() -> crate::System::Runtime::Serialization::KeyValue_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+CollectionDataContract+GenericDictionaryEnumerator_2"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "CollectionDataContract/GenericDictionaryEnumerator`2", feature = "System+Runtime+Serialization+CollectionDataContract+GenericDictionaryEnumerator_2")]
    class CollectionDataContract_GenericDictionaryEnumerator_2<K, V>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::System::Runtime::Serialization::KeyValue_2<K, V>>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub enumerator: __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<K, V>>>,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn get_Current() -> crate::System::Runtime::Serialization::KeyValue_2<K, V>;
        }
    }
}
