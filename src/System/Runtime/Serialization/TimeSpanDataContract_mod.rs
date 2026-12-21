use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+TimeSpanDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "TimeSpanDataContract", feature = "System+Runtime+Serialization+TimeSpanDataContract")]
    class TimeSpanDataContract: crate::System::Runtime::Serialization::PrimitiveDataContract {
        methods {
            ctor fn New_0();
            ctor fn New_XmlDictionaryString_XmlDictionaryString1(name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            virtual(6) fn ReadXmlValue(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>) -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn WriteXmlValue(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_XmlDictionaryString_XmlDictionaryString1(name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = ".ctor";
            virtual(21) fn get_ReadMethodName() -> __il::Gc<__il::Il2CppString>;
            virtual(20) fn get_WriteMethodName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
