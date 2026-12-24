use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+PrimitiveDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "PrimitiveDataContract", feature = "System+Runtime+Serialization+PrimitiveDataContract")]
    class PrimitiveDataContract: crate::System::Runtime::Serialization::DataContract, contract = PrimitiveDataContract_Methods {
        fields {
            pub helper: __il::Gc<crate::System::Runtime::Serialization::PrimitiveDataContract_PrimitiveDataContractCriticalHelper>,
        }
        types {
            #[cfg(feature = "System+Runtime+Serialization+PrimitiveDataContract+PrimitiveDataContractCriticalHelper")]
            pub PrimitiveDataContractCriticalHelper = crate::System::Runtime::Serialization::PrimitiveDataContract_PrimitiveDataContractCriticalHelper;
        }
        methods {
            virtual(19) fn Equals(other: __il::Gc<__il::Il2CppObject>, checkedContracts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Runtime::Serialization::DataContractPairKey>, __il::Gc<__il::Il2CppObject>>>) -> bool;
            static fn GetPrimitiveDataContract_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Serialization::PrimitiveDataContract> = "GetPrimitiveDataContract";
            static fn GetPrimitiveDataContract_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::PrimitiveDataContract> = "GetPrimitiveDataContract";
            inst fn HandleReadValue(obj: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn TryReadNullAtTopLevel(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>) -> bool;
            virtual(5) fn WriteXmlValue(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = ".ctor";
            virtual(13) fn get_CanContainReferences() -> bool;
            virtual(4) fn get_IsBuiltInDataContract() -> bool;
            virtual(14) fn get_IsPrimitive() -> bool;
            abstract(21) fn get_ReadMethodName() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_TopLevelElementNamespace() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            abstract(20) fn get_WriteMethodName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlFormatContentWriterMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_XmlFormatReaderMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_XmlFormatWriterMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+PrimitiveDataContract+PrimitiveDataContractCriticalHelper"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "PrimitiveDataContract/PrimitiveDataContractCriticalHelper", feature = "System+Runtime+Serialization+PrimitiveDataContract+PrimitiveDataContractCriticalHelper")]
    class PrimitiveDataContract_PrimitiveDataContractCriticalHelper: crate::System::Runtime::Serialization::DataContract_DataContractCriticalHelper {
        fields {
            pub xmlFormatWriterMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub xmlFormatContentWriterMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub xmlFormatReaderMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = ".ctor";
            inst fn get_XmlFormatContentWriterMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_XmlFormatReaderMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_XmlFormatWriterMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn set_XmlFormatContentWriterMethod(value: __il::Gc<crate::System::Reflection::MethodInfo>);
            inst fn set_XmlFormatReaderMethod(value: __il::Gc<crate::System::Reflection::MethodInfo>);
            inst fn set_XmlFormatWriterMethod(value: __il::Gc<crate::System::Reflection::MethodInfo>);
        }
    }
}
