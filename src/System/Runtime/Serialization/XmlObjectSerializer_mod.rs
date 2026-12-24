use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlObjectSerializer")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlObjectSerializer", feature = "System+Runtime+Serialization+XmlObjectSerializer")]
    class XmlObjectSerializer: __il::Il2CppObject, contract = XmlObjectSerializer_Methods {
        methods {
            inst fn CheckIfNeedsContractNsAtRoot(name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>, contract: __il::Gc<crate::System::Runtime::Serialization::DataContract>) -> bool;
            static fn CheckNull(obj: __il::Gc<__il::Il2CppObject>, name: __il::Gc<__il::Il2CppString>);
            static fn CreateSerializationExceptionWithReaderDetails(errorMessage: __il::Gc<__il::Il2CppString>, reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>) -> __il::Gc<crate::System::Exception>;
            static fn CreateSerializationException_Exception1(errorMessage: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Runtime::Serialization::SerializationException> = "CreateSerializationException";
            static fn CreateSerializationException_Il2CppString0(errorMessage: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Serialization::SerializationException> = "CreateSerializationException";
            virtual(26) fn GetDeserializeType() -> __il::Gc<crate::System::Type>;
            virtual(25) fn GetSerializeType(graph: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Type>;
            static fn GetTypeInfo(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            static fn GetTypeInfoError(errorMessage: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, innerException: __il::Gc<crate::System::Exception>) -> __il::Gc<__il::Il2CppString>;
            virtual(24) fn InternalIsStartObject(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>) -> bool;
            virtual(23) fn InternalReadObject_DataContractResolver1(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, verifyObjectName: bool, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) -> __il::Gc<__il::Il2CppObject> = "InternalReadObject";
            virtual(22) fn InternalReadObject_XmlReaderDelegator__cordl_bool0(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, verifyObjectName: bool) -> __il::Gc<__il::Il2CppObject> = "InternalReadObject";
            virtual(17) fn InternalWriteEndObject(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>);
            virtual(16) fn InternalWriteObjectContent(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, graph: __il::Gc<__il::Il2CppObject>);
            virtual(14) fn InternalWriteObject_DataContractResolver1(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, graph: __il::Gc<__il::Il2CppObject>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) = "InternalWriteObject";
            virtual(13) fn InternalWriteObject_XmlWriterDelegator_Il2CppObject0(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, graph: __il::Gc<__il::Il2CppObject>) = "InternalWriteObject";
            virtual(15) fn InternalWriteStartObject(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, graph: __il::Gc<__il::Il2CppObject>);
            static fn IsContractDeclared(contract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, declaredContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>) -> bool;
            inst fn IsRootElement(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, contract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) -> bool;
            inst fn IsRootXmlAny(rootName: __il::Gc<crate::System::Xml::XmlDictionaryString>, contract: __il::Gc<crate::System::Runtime::Serialization::DataContract>) -> bool;
            inst fn IsStartElement(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>) -> bool;
            ctor fn New();
            inst fn ReadObjectHandleExceptions_DataContractResolver1(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, verifyObjectName: bool, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) -> __il::Gc<__il::Il2CppObject> = "ReadObjectHandleExceptions";
            inst fn ReadObjectHandleExceptions_XmlReaderDelegator__cordl_bool0(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, verifyObjectName: bool) -> __il::Gc<__il::Il2CppObject> = "ReadObjectHandleExceptions";
            virtual(18) fn ReadObject_Stream0(stream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<__il::Il2CppObject> = "ReadObject";
            virtual(19) fn ReadObject_XmlDictionaryReader1(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>) -> __il::Gc<__il::Il2CppObject> = "ReadObject";
            abstract(21) fn ReadObject_XmlDictionaryReader__cordl_bool3(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, verifyObjectName: bool) -> __il::Gc<__il::Il2CppObject> = "ReadObject";
            virtual(20) fn ReadObject_XmlReader__cordl_bool2(reader: __il::Gc<crate::System::Xml::XmlReader>, verifyObjectName: bool) -> __il::Gc<__il::Il2CppObject> = "ReadObject";
            static fn TryAddLineInfo(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, errorMessage: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn WriteEndObjectHandleExceptions(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>);
            abstract(6) fn WriteEndObject_XmlDictionaryWriter0(writer: __il::Gc<crate::System::Xml::XmlDictionaryWriter>) = "WriteEndObject";
            virtual(10) fn WriteEndObject_XmlWriter1(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "WriteEndObject";
            static fn WriteNull(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>);
            inst fn WriteObjectContentHandleExceptions(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, graph: __il::Gc<__il::Il2CppObject>);
            abstract(5) fn WriteObjectContent_XmlDictionaryWriter0(writer: __il::Gc<crate::System::Xml::XmlDictionaryWriter>, graph: __il::Gc<__il::Il2CppObject>) = "WriteObjectContent";
            virtual(9) fn WriteObjectContent_XmlWriter1(writer: __il::Gc<crate::System::Xml::XmlWriter>, graph: __il::Gc<__il::Il2CppObject>) = "WriteObjectContent";
            inst fn WriteObjectHandleExceptions_DataContractResolver1(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, graph: __il::Gc<__il::Il2CppObject>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) = "WriteObjectHandleExceptions";
            inst fn WriteObjectHandleExceptions_XmlWriterDelegator_Il2CppObject0(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, graph: __il::Gc<__il::Il2CppObject>) = "WriteObjectHandleExceptions";
            virtual(7) fn WriteObject_Stream0(stream: __il::Gc<crate::System::IO::Stream>, graph: __il::Gc<__il::Il2CppObject>) = "WriteObject";
            virtual(11) fn WriteObject_XmlDictionaryWriter1(writer: __il::Gc<crate::System::Xml::XmlDictionaryWriter>, graph: __il::Gc<__il::Il2CppObject>) = "WriteObject";
            inst fn WriteRootElement(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, contract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>, needsContractNsAtRoot: bool);
            inst fn WriteStartObjectHandleExceptions(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, graph: __il::Gc<__il::Il2CppObject>);
            abstract(4) fn WriteStartObject_XmlDictionaryWriter0(writer: __il::Gc<crate::System::Xml::XmlDictionaryWriter>, graph: __il::Gc<__il::Il2CppObject>) = "WriteStartObject";
            virtual(8) fn WriteStartObject_XmlWriter1(writer: __il::Gc<crate::System::Xml::XmlWriter>, graph: __il::Gc<__il::Il2CppObject>) = "WriteStartObject";
            inst fn _ctor() = ".ctor";
            static fn get_FormatterConverter() -> __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>;
            virtual(12) fn get_KnownDataContracts() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>;
        }
    }
}
