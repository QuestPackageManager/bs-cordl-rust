use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlObjectSerializerWriteContextComplex")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlObjectSerializerWriteContextComplex", feature = "System+Runtime+Serialization+XmlObjectSerializerWriteContextComplex")]
    class XmlObjectSerializerWriteContextComplex: crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext {
        fields {
            pub dataContractSurrogate: __il::Gc<crate::System::Runtime::Serialization::IDataContractSurrogate>,
            pub mode: crate::System::Runtime::Serialization::SerializationMode,
            pub binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>,
            pub surrogateSelector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>,
            pub streamingContext: crate::System::Runtime::Serialization::StreamingContext,
            pub surrogateDataContracts: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            virtual(10) fn CheckIfTypeSerializable(memberType: __il::Gc<crate::System::Type>, isMemberTypeSerializable: bool);
            inst fn CheckIfTypeSerializableForSharedTypeMode(memberType: __il::Gc<crate::System::Type>) -> bool;
            virtual(8) fn GetDataContractSkipValidation(typeId: i32, typeHandle: crate::System::RuntimeTypeHandle, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            virtual(7) fn GetDataContract_RuntimeTypeHandle_Type0(typeHandle: crate::System::RuntimeTypeHandle, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetDataContract";
            virtual(9) fn GetDataContract_i32_RuntimeTypeHandle1(id: i32, typeHandle: crate::System::RuntimeTypeHandle) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetDataContract";
            virtual(11) fn GetSurrogatedType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            virtual(13) fn InternalSerialize(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, isDeclaredType: bool, writeXsiType: bool, declaredTypeID: i32, declaredTypeHandle: crate::System::RuntimeTypeHandle);
            inst fn InternalSerializeWithSurrogate(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, isDeclaredType: bool, writeXsiType: bool, declaredTypeID: i32, declaredTypeHandle: crate::System::RuntimeTypeHandle);
            ctor fn New_DataContractSerializer_DataContract_DataContractResolver0(serializer: __il::Gc<crate::System::Runtime::Serialization::DataContractSerializer>, rootTypeDataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>);
            ctor fn New_NetDataContractSerializer_Hashtable1(serializer: __il::Gc<crate::System::Runtime::Serialization::NetDataContractSerializer>, surrogateDataContracts: __il::Gc<crate::System::Collections::Hashtable>);
            virtual(29) fn OnEndHandleReference(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, canContainCyclicReference: bool);
            virtual(28) fn OnHandleReference(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, canContainCyclicReference: bool) -> bool;
            virtual(19) fn WriteAnyType(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<__il::Il2CppObject>);
            virtual(30) fn WriteArraySize(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, _cordl_size: i32);
            virtual(23) fn WriteBase64_XmlDictionaryString_XmlDictionaryString1(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<__il::Il2CppArray<u8>>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteBase64";
            virtual(22) fn WriteBase64_XmlWriterDelegator_Il2CppArray0(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<__il::Il2CppArray<u8>>) = "WriteBase64";
            virtual(16) fn WriteClrTypeInfo_DataContract0(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>) -> bool = "WriteClrTypeInfo";
            virtual(17) fn WriteClrTypeInfo_Type_Il2CppString_Il2CppString1(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataContractType: __il::Gc<crate::System::Type>, clrTypeName: __il::Gc<__il::Il2CppString>, clrAssemblyName: __il::Gc<__il::Il2CppString>) -> bool = "WriteClrTypeInfo";
            virtual(18) fn WriteClrTypeInfo_Type_SerializationInfo2(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataContractType: __il::Gc<crate::System::Type>, serInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>) -> bool = "WriteClrTypeInfo";
            virtual(27) fn WriteQName_XmlDictionaryString_XmlDictionaryString1(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<crate::System::Xml::XmlQualifiedName>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteQName";
            virtual(26) fn WriteQName_XmlWriterDelegator_XmlQualifiedName0(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<crate::System::Xml::XmlQualifiedName>) = "WriteQName";
            virtual(21) fn WriteString_XmlDictionaryString_XmlDictionaryString1(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<__il::Il2CppString>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteString";
            virtual(20) fn WriteString_XmlWriterDelegator_Il2CppString0(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<__il::Il2CppString>) = "WriteString";
            virtual(25) fn WriteUri_XmlDictionaryString_XmlDictionaryString1(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<crate::System::Uri>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "WriteUri";
            virtual(24) fn WriteUri_XmlWriterDelegator_Uri0(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<crate::System::Uri>) = "WriteUri";
            inst fn _ctor_DataContractSerializer_DataContract_DataContractResolver0(serializer: __il::Gc<crate::System::Runtime::Serialization::DataContractSerializer>, rootTypeDataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) = ".ctor";
            inst fn _ctor_NetDataContractSerializer_Hashtable1(serializer: __il::Gc<crate::System::Runtime::Serialization::NetDataContractSerializer>, surrogateDataContracts: __il::Gc<crate::System::Collections::Hashtable>) = ".ctor";
            virtual(4) fn get_Mode() -> crate::System::Runtime::Serialization::SerializationMode;
        }
    }
}
