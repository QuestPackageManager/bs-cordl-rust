use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlDataContract", feature = "System+Runtime+Serialization+XmlDataContract")]
    class XmlDataContract: crate::System::Runtime::Serialization::DataContract {
        fields {
            pub helper: __il::Gc<crate::System::Runtime::Serialization::XmlDataContract_XmlDataContractCriticalHelper>,
        }
        types {
            #[cfg(feature = "System+Runtime+Serialization+XmlDataContract+XmlDataContractCriticalHelper")]
            pub XmlDataContractCriticalHelper = crate::System::Runtime::Serialization::XmlDataContract_XmlDataContractCriticalHelper;
        }
        methods {
            virtual(19) fn Equals(other: __il::Gc<__il::Il2CppObject>, checkedContracts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Runtime::Serialization::DataContractPairKey>, __il::Gc<__il::Il2CppObject>>>) -> bool;
            inst fn GenerateCreateXmlSerializableDelegate() -> __il::Gc<crate::System::Runtime::Serialization::CreateXmlSerializableDelegate>;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            virtual(6) fn ReadXmlValue(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>) -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn WriteXmlValue(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext>);
            inst fn _GenerateCreateXmlSerializableDelegate_b__39_0() -> __il::Gc<crate::System::Xml::Serialization::IXmlSerializable> = "<GenerateCreateXmlSerializableDelegate>b__39_0";
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            virtual(13) fn get_CanContainReferences() -> bool;
            inst fn get_CreateXmlSerializableDelegate() -> __il::Gc<crate::System::Runtime::Serialization::CreateXmlSerializableDelegate>;
            virtual(10) fn get_HasRoot() -> bool;
            inst fn get_IsAnonymous() -> bool;
            virtual(4) fn get_IsBuiltInDataContract() -> bool;
            virtual(7) fn get_KnownDataContracts() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>;
            virtual(11) fn get_TopLevelElementName() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            virtual(12) fn get_TopLevelElementNamespace() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+XmlDataContract+XmlDataContractCriticalHelper"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlDataContract/XmlDataContractCriticalHelper", feature = "System+Runtime+Serialization+XmlDataContract+XmlDataContractCriticalHelper")]
    class XmlDataContract_XmlDataContractCriticalHelper: crate::System::Runtime::Serialization::DataContract_DataContractCriticalHelper {
        fields {
            pub knownDataContracts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>,
            pub isKnownTypeAttributeChecked: bool,
            pub topLevelElementName: __il::Gc<crate::System::Xml::XmlDictionaryString>,
            pub topLevelElementNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>,
            pub isTopLevelElementNullable: bool,
            pub xsdType: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>,
            pub hasRoot: bool,
            pub createXmlSerializable: __il::Gc<crate::System::Runtime::Serialization::CreateXmlSerializableDelegate>,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_CreateXmlSerializableDelegate() -> __il::Gc<crate::System::Runtime::Serialization::CreateXmlSerializableDelegate>;
            virtual(7) fn get_HasRoot() -> bool;
            inst fn get_IsAnonymous() -> bool;
            virtual(5) fn get_KnownDataContracts() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>;
            virtual(9) fn get_TopLevelElementName() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            virtual(10) fn get_TopLevelElementNamespace() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            inst fn set_CreateXmlSerializableDelegate(value: __il::Gc<crate::System::Runtime::Serialization::CreateXmlSerializableDelegate>);
            virtual(8) fn set_HasRoot(value: bool);
            inst fn set_XsdType(value: __il::Gc<crate::System::Xml::Schema::XmlSchemaType>);
        }
    }
}
