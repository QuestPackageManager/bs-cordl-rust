use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlObjectSerializerReadContext")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlObjectSerializerReadContext", feature = "System+Runtime+Serialization+XmlObjectSerializerReadContext")]
    class XmlObjectSerializerReadContext: crate::System::Runtime::Serialization::XmlObjectSerializerContext {
        fields {
            pub attributes: __il::Gc<crate::System::Runtime::Serialization::Attributes>,
            pub deserializedObjects: __il::Gc<crate::System::Runtime::Serialization::HybridObjectCache>,
            pub xmlSerializableReader: __il::Gc<crate::System::Runtime::Serialization::XmlSerializableReader>,
            pub xmlDocument: __il::Gc<crate::System::Xml::XmlDocument>,
            pub attributesInXmlData: __il::Gc<crate::System::Runtime::Serialization::Attributes>,
            pub extensionDataReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>,
            pub getOnlyCollectionValue: __il::Gc<__il::Il2CppObject>,
            pub isGetOnlyCollection: bool,
        }
        methods {
            inst fn AddNamespaceDeclaration(prefix: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlAttribute>;
            inst fn AddNewObject(obj: __il::Gc<__il::Il2CppObject>);
            inst fn AddNewObjectWithId(id: __il::Gc<__il::Il2CppString>, obj: __il::Gc<__il::Il2CppObject>);
            inst fn CheckEndOfArray(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, arraySize: i32, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            static fn CreateContext(serializer: __il::Gc<crate::System::Runtime::Serialization::DataContractSerializer>, rootTypeDataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) -> __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>;
            virtual(22) fn CreateReaderDelegatorForReader(xmlReader: __il::Gc<crate::System::Xml::XmlReader>) -> __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>;
            inst fn CreateReaderOverChildNodes(xmlAttributes: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Xml::XmlAttribute>>>, xmlChildNodes: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Xml::XmlNode>>>) -> __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>;
            static fn CreateUnexpectedStateException(expectedState: crate::System::Xml::XmlNodeType, xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>) -> __il::Gc<crate::System::Exception>;
            static fn CreateWrapperXmlElement(document: __il::Gc<crate::System::Xml::XmlDocument>, xmlAttributes: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Xml::XmlAttribute>>>, xmlChildNodes: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Xml::XmlNode>>>, prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn DeserializeFromExtensionData(dataNode: __il::Gc<crate::System::Runtime::Serialization::IDataNode>, _cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            static fn EnsureArraySize<T>(array: __il::Gc<__il::Il2CppArray<T>>, index: i32) -> __il::Gc<__il::Il2CppArray<T>>;
            virtual(17) fn GetArraySize() -> i32;
            inst fn GetCollectionMember() -> __il::Gc<__il::Il2CppObject>;
            inst fn GetExistingObject(id: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetExistingObjectOrExtensionData(id: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetMemberIndex(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>, memberNamespaces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>, memberIndex: i32, extensionData: __il::Gc<crate::System::Runtime::Serialization::ExtensionDataObject>) -> i32;
            inst fn GetMemberIndexWithRequiredMembers(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>, memberNamespaces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>, memberIndex: i32, requiredIndex: i32, extensionData: __il::Gc<crate::System::Runtime::Serialization::ExtensionDataObject>) -> i32;
            inst fn GetObjectId() -> __il::Gc<__il::Il2CppString>;
            inst fn GetRealObject(obj: __il::Gc<crate::System::Runtime::Serialization::IObjectReference>, id: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn HandleMemberNotFound(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, extensionData: __il::Gc<crate::System::Runtime::Serialization::ExtensionDataObject>, memberIndex: i32);
            inst fn HandleUnknownElement(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, extensionData: __il::Gc<crate::System::Runtime::Serialization::ExtensionDataObject>, memberIndex: i32);
            inst fn InitializeExtensionDataNode(dataNode: __il::Gc<crate::System::Runtime::Serialization::IDataNode>, dataContractName: __il::Gc<__il::Il2CppString>, dataContractNamespace: __il::Gc<__il::Il2CppString>);
            inst fn InternalDeserialize_Il2CppString_Il2CppString_Type_ByRefMut3(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, declaredType: __il::Gc<crate::System::Type>, dataContract: __il::ByRefMut<__il::Gc<crate::System::Runtime::Serialization::DataContract>>) -> __il::Gc<__il::Il2CppObject> = "InternalDeserialize";
            virtual(15) fn InternalDeserialize_Type_DataContract_Il2CppString_Il2CppString2(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, declaredType: __il::Gc<crate::System::Type>, dataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "InternalDeserialize";
            virtual(14) fn InternalDeserialize_Type_Il2CppString_Il2CppString1(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, declaredType: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "InternalDeserialize";
            virtual(13) fn InternalDeserialize_i32_RuntimeTypeHandle_Il2CppString_Il2CppString0(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, id: i32, declaredTypeHandle: crate::System::RuntimeTypeHandle, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "InternalDeserialize";
            inst fn IsContentNode(nodeType: crate::System::Xml::XmlNodeType) -> bool;
            virtual(24) fn IsReadingClassExtensionData(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>) -> bool;
            virtual(23) fn IsReadingCollectionExtensionData(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>) -> bool;
            static fn MoveToNextElement(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>) -> bool;
            ctor fn New(serializer: __il::Gc<crate::System::Runtime::Serialization::DataContractSerializer>, rootTypeDataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>);
            static fn ParseQualifiedName(qname: __il::Gc<__il::Il2CppString>, xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, name: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, ns: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, prefix: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            static fn Read(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>);
            inst fn ReadAndResolveUnknownXmlData(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, namespaces: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>, dataContractName: __il::Gc<__il::Il2CppString>, dataContractNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Serialization::IDataNode>;
            virtual(16) fn ReadAttributes(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>);
            virtual(21) fn ReadDataContractValue(dataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadExtensionDataMember(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, memberIndex: i32) -> __il::Gc<crate::System::Runtime::Serialization::ExtensionDataMember>;
            inst fn ReadExtensionDataValue_Il2CppString_Il2CppString1(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, dataContractName: __il::Gc<__il::Il2CppString>, dataContractNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Serialization::IDataNode> = "ReadExtensionDataValue";
            inst fn ReadExtensionDataValue_XmlReaderDelegator0(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>) -> __il::Gc<crate::System::Runtime::Serialization::IDataNode> = "ReadExtensionDataValue";
            inst fn ReadIXmlSerializable_XmlReaderDelegator_XmlDataContract__cordl_bool0(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, xmlDataContract: __il::Gc<crate::System::Runtime::Serialization::XmlDataContract>, isMemberType: bool) -> __il::Gc<__il::Il2CppObject> = "ReadIXmlSerializable";
            static fn ReadIXmlSerializable_XmlSerializableReader_XmlReaderDelegator_XmlDataContract__cordl_bool1(xmlSerializableReader: __il::Gc<crate::System::Runtime::Serialization::XmlSerializableReader>, xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, xmlDataContract: __il::Gc<crate::System::Runtime::Serialization::XmlDataContract>, isMemberType: bool) -> __il::Gc<__il::Il2CppObject> = "ReadIXmlSerializable";
            inst fn ReadIfNullOrRef(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, memberType: __il::Gc<crate::System::Type>, isMemberTypeSerializable: bool) -> __il::Gc<__il::Il2CppString>;
            virtual(20) fn ReadPrimitiveExtensionDataValue(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, dataContractName: __il::Gc<__il::Il2CppString>, dataContractNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Serialization::IDataNode>;
            static fn ReadRootIXmlSerializable(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, xmlDataContract: __il::Gc<crate::System::Runtime::Serialization::XmlDataContract>, isMemberType: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadSerializationInfo(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>;
            inst fn ReadUnknownClassData(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, dataContractName: __il::Gc<__il::Il2CppString>, dataContractNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Serialization::ClassDataNode>;
            inst fn ReadUnknownCollectionData(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, dataContractName: __il::Gc<__il::Il2CppString>, dataContractNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Serialization::CollectionDataNode>;
            inst fn ReadUnknownISerializableData(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, dataContractName: __il::Gc<__il::Il2CppString>, dataContractNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Serialization::ISerializableDataNode>;
            inst fn ReadUnknownPrimitiveData(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, _cordl_type: __il::Gc<crate::System::Type>, dataContractName: __il::Gc<__il::Il2CppString>, dataContractNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Serialization::IDataNode>;
            inst fn ReadUnknownXmlData(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, dataContractName: __il::Gc<__il::Il2CppString>, dataContractNamespace: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Serialization::IDataNode>;
            inst fn ReplaceDeserializedObject(id: __il::Gc<__il::Il2CppString>, oldObj: __il::Gc<__il::Il2CppObject>, newObj: __il::Gc<__il::Il2CppObject>);
            inst fn ReplaceScopedKnownTypesTop(knownDataContracts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>, knownTypesAddedInCurrentScope: bool) -> bool;
            inst fn ResetAttributes();
            virtual(18) fn ResolveDataContractFromTypeName() -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            inst fn SkipUnknownElement(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>);
            virtual(19) fn StartReadExtensionDataValue(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>);
            inst fn StoreCollectionMemberInfo(collectionMember: __il::Gc<__il::Il2CppObject>);
            static fn ThrowArrayExceededSizeException(arraySize: i32, _cordl_type: __il::Gc<crate::System::Type>);
            static fn ThrowNullValueReturnedForGetOnlyCollectionException(_cordl_type: __il::Gc<crate::System::Type>);
            static fn ThrowRequiredMemberMissingException(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, memberIndex: i32, requiredIndex: i32, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>);
            static fn TrimArraySize<T>(array: __il::Gc<__il::Il2CppArray<T>>, _cordl_size: i32) -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn TryHandleNullOrRef(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, declaredType: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, retObj: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            inst fn _ctor(serializer: __il::Gc<crate::System::Runtime::Serialization::DataContractSerializer>, rootTypeDataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) = ".ctor";
            inst fn get_DeserializedObjects() -> __il::Gc<crate::System::Runtime::Serialization::HybridObjectCache>;
            inst fn get_Document() -> __il::Gc<crate::System::Xml::XmlDocument>;
            virtual(5) fn get_IsGetOnlyCollection() -> bool;
            virtual(6) fn set_IsGetOnlyCollection(value: bool);
        }
    }
}
