use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+QNameDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "QNameDataContract", feature = "System+Runtime+Serialization+QNameDataContract")]
    class QNameDataContract: crate::System::Runtime::Serialization::PrimitiveDataContract {
        methods {
            ctor fn New();
            virtual(6) fn ReadXmlValue(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>) -> __il::Gc<__il::Il2CppObject>;
            virtual(15) fn WriteRootElement(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            virtual(5) fn WriteXmlValue(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext>);
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_IsPrimitive() -> bool;
            virtual(21) fn get_ReadMethodName() -> __il::Gc<__il::Il2CppString>;
            virtual(20) fn get_WriteMethodName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
