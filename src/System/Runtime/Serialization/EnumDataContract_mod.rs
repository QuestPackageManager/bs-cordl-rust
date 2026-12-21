use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+EnumDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "EnumDataContract", feature = "System+Runtime+Serialization+EnumDataContract")]
    class EnumDataContract: crate::System::Runtime::Serialization::DataContract {
        fields {
            pub helper: __il::Gc<crate::System::Runtime::Serialization::EnumDataContract_EnumDataContractCriticalHelper>,
        }
        types {
            #[cfg(feature = "System+Runtime+Serialization+EnumDataContract+EnumDataContractCriticalHelper")]
            pub EnumDataContractCriticalHelper = crate::System::Runtime::Serialization::EnumDataContract_EnumDataContractCriticalHelper;
        }
        methods {
            virtual(19) fn Equals(other: __il::Gc<__il::Il2CppObject>, checkedContracts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Runtime::Serialization::DataContractPairKey>, __il::Gc<__il::Il2CppObject>>>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn ReadEnumValue_Il2CppString_i32_i32_1(value: __il::Gc<__il::Il2CppString>, index: i32, count: i32) -> i64 = "ReadEnumValue";
            inst fn ReadEnumValue_XmlReaderDelegator0(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>) -> __il::Gc<__il::Il2CppObject> = "ReadEnumValue";
            virtual(6) fn ReadXmlValue(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>) -> __il::Gc<__il::Il2CppObject>;
            inst fn WriteEnumValue(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, value: __il::Gc<__il::Il2CppObject>);
            virtual(5) fn WriteXmlValue(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            virtual(13) fn get_CanContainReferences() -> bool;
            inst fn get_ChildElementNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>;
            inst fn get_IsFlags() -> bool;
            inst fn get_IsULong() -> bool;
            inst fn get_Members() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Runtime::Serialization::DataMember>>>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::Generic::List_1<i64>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+EnumDataContract+EnumDataContractCriticalHelper"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "EnumDataContract/EnumDataContractCriticalHelper", feature = "System+Runtime+Serialization+EnumDataContract+EnumDataContractCriticalHelper")]
    class EnumDataContract_EnumDataContractCriticalHelper: crate::System::Runtime::Serialization::DataContract_DataContractCriticalHelper {
        fields {
            pub baseContractName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub members: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Runtime::Serialization::DataMember>>>,
            pub values: __il::Gc<crate::System::Collections::Generic::List_1<i64>>,
            pub isULong: bool,
            pub isFlags: bool,
            pub hasDataContract: bool,
            pub childElementNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>,
        }
        methods {
            static fn Add(_cordl_type: __il::Gc<crate::System::Type>, localName: __il::Gc<__il::Il2CppString>);
            static fn GetBaseContractName(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn ImportBaseType(baseType: __il::Gc<crate::System::Type>);
            inst fn ImportDataMembers();
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_ChildElementNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>;
            inst fn get_IsFlags() -> bool;
            inst fn get_IsULong() -> bool;
            inst fn get_Members() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Runtime::Serialization::DataMember>>>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::Generic::List_1<i64>>;
            inst fn set_IsFlags(value: bool);
        }
    }
}
