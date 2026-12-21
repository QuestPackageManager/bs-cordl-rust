use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlObjectSerializerWriteContext")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlObjectSerializerWriteContext", feature = "System+Runtime+Serialization+XmlObjectSerializerWriteContext")]
    class XmlObjectSerializerWriteContext: crate::System::Runtime::Serialization::XmlObjectSerializerContext {
        fields {
            pub byValObjectsInScope: crate::System::Runtime::Serialization::ObjectReferenceStack,
            pub xmlSerializableWriter: __il::Gc<crate::System::Runtime::Serialization::XmlSerializableWriter>,
            pub preserveObjectReferences: bool,
            pub serializedObjects: __il::Gc<crate::System::Runtime::Serialization::ObjectToIdCache>,
            pub isGetOnlyCollection: bool,
            pub unsafeTypeForwardingEnabled: bool,
            pub serializeReadOnlyTypes: bool,
        }
        methods {
            static fn CreateContext_DataContractSerializer_DataContract_DataContractResolver0(serializer: __il::Gc<crate::System::Runtime::Serialization::DataContractSerializer>, rootTypeDataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) -> __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext> = "CreateContext";
            static fn CreateContext_NetDataContractSerializer_Hashtable1(serializer: __il::Gc<crate::System::Runtime::Serialization::NetDataContractSerializer>, surrogateDataContracts: __il::Gc<crate::System::Collections::Hashtable>) -> __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext> = "CreateContext";
            static fn GetDefaultValue<T>() -> T;
            static fn GetHasValue<T>(value: crate::System::Nullable_1<T>) -> bool;
            static fn GetNullableValue<T>(value: crate::System::Nullable_1<T>) -> T;
            inst fn GetObjectData(obj: __il::Gc<crate::System::Runtime::Serialization::ISerializable>, serInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn HandleGraphAtTopLevel(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, contract: __il::Gc<crate::System::Runtime::Serialization::DataContract>);
            inst fn IncrementArrayCount(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, array: __il::Gc<crate::System::Array>);
            inst fn IncrementCollectionCountGeneric<T>(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, collection: __il::Gc<crate::System::Collections::Generic::ICollection_1<T>>);
            inst fn IncrementCollectionCount_ICollection0(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, collection: __il::Gc<crate::System::Collections::ICollection>) = "IncrementCollectionCount";
            inst fn IncrementCollectionCount_i32_1(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, _cordl_size: i32) = "IncrementCollectionCount";
            virtual(13) fn InternalSerialize(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, isDeclaredType: bool, writeXsiType: bool, declaredTypeID: i32, declaredTypeHandle: crate::System::RuntimeTypeHandle);
            inst fn InternalSerializeReference(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, isDeclaredType: bool, writeXsiType: bool, declaredTypeID: i32, declaredTypeHandle: crate::System::RuntimeTypeHandle);
            ctor fn New_DataContractSerializer_DataContract_DataContractResolver0(serializer: __il::Gc<crate::System::Runtime::Serialization::DataContractSerializer>, rootTypeDataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, resolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>);
            ctor fn New_NetDataContractSerializer1(serializer: __il::Gc<crate::System::Runtime::Serialization::NetDataContractSerializer>);
            virtual(29) fn OnEndHandleReference(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, canContainCyclicReference: bool);
            inst fn OnHandleIsReference(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, contract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(28) fn OnHandleReference(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, canContainCyclicReference: bool) -> bool;
            inst fn ResolveType(objectType: __il::Gc<crate::System::Type>, declaredType: __il::Gc<crate::System::Type>, typeName: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>, typeNamespace: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool;
            inst fn SerializeAndVerifyType(dataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, verifyKnownType: bool, declaredTypeHandle: crate::System::RuntimeTypeHandle, declaredType: __il::Gc<crate::System::Type>);
            virtual(15) fn SerializeWithXsiType(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, objectTypeHandle: crate::System::RuntimeTypeHandle, objectType: __il::Gc<crate::System::Type>, declaredTypeID: i32, declaredTypeHandle: crate::System::RuntimeTypeHandle, declaredType: __il::Gc<crate::System::Type>);
            virtual(14) fn SerializeWithXsiTypeAtTopLevel(dataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, originalDeclaredTypeHandle: crate::System::RuntimeTypeHandle, graphType: __il::Gc<crate::System::Type>);
            inst fn SerializeWithoutXsiType(dataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, declaredTypeHandle: crate::System::RuntimeTypeHandle);
            inst fn StoreIsGetOnlyCollection();
            static fn ThrowRequiredMemberMustBeEmitted(memberName: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>);
            inst fn TryWriteDeserializedExtensionData(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataNode: __il::Gc<crate::System::Runtime::Serialization::IDataNode>) -> bool;
            virtual(19) fn WriteAnyType(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<__il::Il2CppObject>);
            virtual(30) fn WriteArraySize(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, _cordl_size: i32);
            virtual(23) fn WriteBase64_XmlDictionaryString_XmlDictionaryString1(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<__il::Il2CppArray<u8>>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteBase64";
            virtual(22) fn WriteBase64_XmlWriterDelegator_Il2CppArray0(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<__il::Il2CppArray<u8>>) = "WriteBase64";
            virtual(16) fn WriteClrTypeInfo_DataContract0(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>) -> bool = "WriteClrTypeInfo";
            virtual(17) fn WriteClrTypeInfo_Type_Il2CppString_Il2CppString1(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataContractType: __il::Gc<crate::System::Type>, clrTypeName: __il::Gc<__il::Il2CppString>, clrAssemblyName: __il::Gc<__il::Il2CppString>) -> bool = "WriteClrTypeInfo";
            virtual(18) fn WriteClrTypeInfo_Type_SerializationInfo2(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataContractType: __il::Gc<crate::System::Type>, serInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>) -> bool = "WriteClrTypeInfo";
            virtual(32) fn WriteDataContractValue(dataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, declaredTypeHandle: crate::System::RuntimeTypeHandle);
            inst fn WriteExtensionClassData(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataNode: __il::Gc<crate::System::Runtime::Serialization::ClassDataNode>);
            inst fn WriteExtensionCollectionData(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataNode: __il::Gc<crate::System::Runtime::Serialization::CollectionDataNode>);
            inst fn WriteExtensionData(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, extensionData: __il::Gc<crate::System::Runtime::Serialization::ExtensionDataObject>, memberIndex: i32);
            inst fn WriteExtensionDataMember(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, member: __il::Gc<crate::System::Runtime::Serialization::ExtensionDataMember>);
            virtual(31) fn WriteExtensionDataTypeInfo(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataNode: __il::Gc<crate::System::Runtime::Serialization::IDataNode>);
            inst fn WriteExtensionDataValue(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataNode: __il::Gc<crate::System::Runtime::Serialization::IDataNode>);
            inst fn WriteExtensionISerializableData(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataNode: __il::Gc<crate::System::Runtime::Serialization::ISerializableDataNode>);
            inst fn WriteExtensionXmlData(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataNode: __il::Gc<crate::System::Runtime::Serialization::XmlDataNode>);
            inst fn WriteISerializable(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<crate::System::Runtime::Serialization::ISerializable>);
            static fn WriteIXmlSerializable_XmlSerializableWriter1(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, xmlSerializableWriter: __il::Gc<crate::System::Runtime::Serialization::XmlSerializableWriter>) = "WriteIXmlSerializable";
            inst fn WriteIXmlSerializable_XmlWriterDelegator_Il2CppObject0(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>) = "WriteIXmlSerializable";
            inst fn WriteNull_Type__cordl_bool0(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, memberType: __il::Gc<crate::System::Type>, isMemberTypeSerializable: bool) = "WriteNull";
            inst fn WriteNull_Type__cordl_bool_XmlDictionaryString_XmlDictionaryString1(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, memberType: __il::Gc<crate::System::Type>, isMemberTypeSerializable: bool, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteNull";
            virtual(33) fn WriteNull_XmlWriterDelegator2(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>) = "WriteNull";
            virtual(27) fn WriteQName_XmlDictionaryString_XmlDictionaryString1(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<crate::System::Xml::XmlQualifiedName>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteQName";
            virtual(26) fn WriteQName_XmlWriterDelegator_XmlQualifiedName0(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<crate::System::Xml::XmlQualifiedName>) = "WriteQName";
            inst fn WriteResolvedTypeInfo(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, objectType: __il::Gc<crate::System::Type>, declaredType: __il::Gc<crate::System::Type>);
            static fn WriteRootIXmlSerializable(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>);
            inst fn WriteSerializationInfo(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, objType: __il::Gc<crate::System::Type>, serInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>);
            virtual(21) fn WriteString_XmlDictionaryString_XmlDictionaryString1(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<__il::Il2CppString>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteString";
            virtual(20) fn WriteString_XmlWriterDelegator_Il2CppString0(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<__il::Il2CppString>) = "WriteString";
            virtual(34) fn WriteTypeInfo_DataContract_DataContract0(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, contract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, declaredContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>) -> bool = "WriteTypeInfo";
            virtual(35) fn WriteTypeInfo_Il2CppString_Il2CppString1(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataContractName: __il::Gc<__il::Il2CppString>, dataContractNamespace: __il::Gc<__il::Il2CppString>) = "WriteTypeInfo";
            virtual(36) fn WriteTypeInfo_XmlDictionaryString_XmlDictionaryString2(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataContractName: __il::Gc<crate::System::Xml::XmlDictionaryString>, dataContractNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteTypeInfo";
            virtual(25) fn WriteUri_XmlDictionaryString_XmlDictionaryString1(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<crate::System::Uri>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteUri";
            virtual(24) fn WriteUri_XmlWriterDelegator_Uri0(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<crate::System::Uri>) = "WriteUri";
            inst fn _ctor_DataContractSerializer_DataContract_DataContractResolver0(serializer: __il::Gc<crate::System::Runtime::Serialization::DataContractSerializer>, rootTypeDataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, resolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) = ".ctor";
            inst fn _ctor_NetDataContractSerializer1(serializer: __il::Gc<crate::System::Runtime::Serialization::NetDataContractSerializer>) = ".ctor";
            virtual(5) fn get_IsGetOnlyCollection() -> bool;
            inst fn get_SerializeReadOnlyTypes() -> bool;
            inst fn get_SerializedObjects() -> __il::Gc<crate::System::Runtime::Serialization::ObjectToIdCache>;
            inst fn get_UnsafeTypeForwardingEnabled() -> bool;
            virtual(6) fn set_IsGetOnlyCollection(value: bool);
        }
    }
}
