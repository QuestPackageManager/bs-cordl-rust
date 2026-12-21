use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ClassDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ClassDataContract", feature = "System+Runtime+Serialization+ClassDataContract")]
    class ClassDataContract: crate::System::Runtime::Serialization::DataContract {
        fields {
            pub ContractNamespaces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>,
            pub MemberNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>,
            pub MemberNamespaces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>,
            pub childElementNamespaces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>,
            pub helper: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract_ClassDataContractCriticalHelper>,
        }
        types {
            #[cfg(feature = "System+Runtime+Serialization+ClassDataContract+ClassDataContractCriticalHelper")]
            pub ClassDataContractCriticalHelper = crate::System::Runtime::Serialization::ClassDataContract_ClassDataContractCriticalHelper;
            #[cfg(feature = "System+Runtime+Serialization+ClassDataContract+DataMemberComparer")]
            pub DataMemberComparer = crate::System::Runtime::Serialization::ClassDataContract_DataMemberComparer;
        }
        methods {
            static fn CheckAndAddMember(members: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Runtime::Serialization::DataMember>>>, memberContract: __il::Gc<crate::System::Runtime::Serialization::DataMember>, memberNamesTable: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Runtime::Serialization::DataMember>>>);
            inst fn CreateChildElementNamespaces() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>;
            static fn CreateClassDataContractForKeyValue(_cordl_type: __il::Gc<crate::System::Type>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>;
            virtual(19) fn Equals(other: __il::Gc<__il::Il2CppObject>, checkedContracts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Runtime::Serialization::DataContractPairKey>, __il::Gc<__il::Il2CppObject>>>) -> bool;
            static fn GetChildNamespaceToDeclare(dataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, childType: __il::Gc<crate::System::Type>, dictionary: __il::Gc<crate::System::Xml::XmlDictionary>) -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetISerializableConstructor() -> __il::Gc<crate::System::Reflection::ConstructorInfo>;
            inst fn GetNonAttributedTypeConstructor() -> __il::Gc<crate::System::Reflection::ConstructorInfo>;
            inst fn InitClassDataContract();
            inst fn IsEveryDataMemberOptional(dataMembers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Runtime::Serialization::DataMember>>>) -> bool;
            static fn IsNonAttributedTypeValidForSerialization(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New_Type0(_cordl_type: __il::Gc<crate::System::Type>);
            ctor fn New_XmlDictionaryString_Il2CppArray1(_cordl_type: __il::Gc<crate::System::Type>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            virtual(6) fn ReadXmlValue(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>) -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn WriteXmlValue(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext>);
            inst fn _ctor_Type0(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn _ctor_XmlDictionaryString_Il2CppArray1(_cordl_type: __il::Gc<crate::System::Type>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn get_BaseContract() -> __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>;
            inst fn get_ChildElementNamespaces() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>;
            inst fn get_DeserializationExceptionMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ExtensionDataSetMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_HasExtensionData() -> bool;
            virtual(8) fn get_IsISerializable() -> bool;
            inst fn get_IsNonAttributedType() -> bool;
            inst fn get_IsReadOnlyContract() -> bool;
            virtual(7) fn get_KnownDataContracts() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>;
            inst fn get_Members() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Runtime::Serialization::DataMember>>>;
            inst fn get_OnDeserialized() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_OnDeserializing() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_OnSerialized() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_OnSerializing() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_SerializationExceptionMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlFormatReaderDelegate() -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatClassReaderDelegate>;
            inst fn get_XmlFormatWriterDelegate() -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatClassWriterDelegate>;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+ClassDataContract+ClassDataContractCriticalHelper"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ClassDataContract/ClassDataContractCriticalHelper", feature = "System+Runtime+Serialization+ClassDataContract+ClassDataContractCriticalHelper")]
    class ClassDataContract_ClassDataContractCriticalHelper: crate::System::Runtime::Serialization::DataContract_DataContractCriticalHelper {
        fields {
            pub baseContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>,
            pub members: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Runtime::Serialization::DataMember>>>,
            pub onSerializing: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub onSerialized: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub onDeserializing: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub onDeserialized: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub extensionDataSetMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub knownDataContracts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>,
            pub serializationExceptionMessage: __il::Gc<__il::Il2CppString>,
            pub isISerializable: bool,
            pub isKnownTypeAttributeChecked: bool,
            pub isMethodChecked: bool,
            pub hasExtensionData: bool,
            pub isNonAttributedType: bool,
            pub hasDataContract: bool,
            pub childElementNamespaces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>,
            pub xmlFormatReaderDelegate: __il::Gc<crate::System::Runtime::Serialization::XmlFormatClassReaderDelegate>,
            pub xmlFormatWriterDelegate: __il::Gc<crate::System::Runtime::Serialization::XmlFormatClassWriterDelegate>,
            pub ContractNamespaces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>,
            pub MemberNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>,
            pub MemberNamespaces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>,
        }
        types {
            #[cfg(feature = "System+Runtime+Serialization+ClassDataContract+ClassDataContractCriticalHelper+DataMemberConflictComparer")]
            pub DataMemberConflictComparer = crate::System::Runtime::Serialization::ClassDataContract_ClassDataContractCriticalHelper_DataMemberConflictComparer;
            #[cfg(feature = "System+Runtime+Serialization+ClassDataContract+ClassDataContractCriticalHelper+Member")]
            pub Member = crate::System::Runtime::Serialization::ClassDataContract_ClassDataContractCriticalHelper_Member;
        }
        methods {
            inst fn EnsureIsReferenceImported(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn EnsureMethodsImported();
            inst fn GetISerializableConstructor() -> __il::Gc<crate::System::Reflection::ConstructorInfo>;
            inst fn GetNonAttributedTypeConstructor() -> __il::Gc<crate::System::Reflection::ConstructorInfo>;
            inst fn GetStableNameAndSetHasDataContract(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            inst fn ImportDataMembers();
            static fn IsMethodOverriding(method: __il::Gc<crate::System::Reflection::MethodInfo>) -> bool;
            static fn IsValidCallback(method: __il::Gc<crate::System::Reflection::MethodInfo>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>, attributeType: __il::Gc<crate::System::Type>, currentCallback: __il::Gc<crate::System::Reflection::MethodInfo>, prevAttributeType: __il::ByRefMut<__il::Gc<crate::System::Type>>) -> bool;
            inst fn IsValidExtensionDataSetMethod(method: __il::Gc<crate::System::Reflection::MethodInfo>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>) -> bool;
            ctor fn New_Type0(_cordl_type: __il::Gc<crate::System::Type>);
            ctor fn New_XmlDictionaryString_Il2CppArray1(_cordl_type: __il::Gc<crate::System::Type>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn SetIfGetOnlyCollection(memberContract: __il::Gc<crate::System::Runtime::Serialization::DataMember>, skipIfReadOnlyContract: bool) -> bool;
            inst fn SetIfMembersHaveConflict(members: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Runtime::Serialization::DataMember>>>);
            inst fn SetIsNonAttributedType(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor_Type0(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn _ctor_XmlDictionaryString_Il2CppArray1(_cordl_type: __il::Gc<crate::System::Type>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn get_BaseContract() -> __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>;
            inst fn get_ChildElementNamespaces() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>;
            inst fn get_DeserializationExceptionMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ExtensionDataSetMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_HasDataContract() -> bool;
            inst fn get_HasExtensionData() -> bool;
            virtual(6) fn get_IsISerializable() -> bool;
            inst fn get_IsNonAttributedType() -> bool;
            virtual(5) fn get_KnownDataContracts() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>;
            inst fn get_Members() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Runtime::Serialization::DataMember>>>;
            inst fn get_OnDeserialized() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_OnDeserializing() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_OnSerialized() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_OnSerializing() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            static fn get_SerInfoCtorArgs() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            inst fn get_SerializationExceptionMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_XmlFormatReaderDelegate() -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatClassReaderDelegate>;
            inst fn get_XmlFormatWriterDelegate() -> __il::Gc<crate::System::Runtime::Serialization::XmlFormatClassWriterDelegate>;
            inst fn set_BaseContract(value: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>);
            inst fn set_ChildElementNamespaces(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>);
            inst fn set_XmlFormatReaderDelegate(value: __il::Gc<crate::System::Runtime::Serialization::XmlFormatClassReaderDelegate>);
            inst fn set_XmlFormatWriterDelegate(value: __il::Gc<crate::System::Runtime::Serialization::XmlFormatClassWriterDelegate>);
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+ClassDataContract+ClassDataContractCriticalHelper+DataMemberConflictComparer"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ClassDataContract/ClassDataContractCriticalHelper/DataMemberConflictComparer", feature = "System+Runtime+Serialization+ClassDataContract+ClassDataContractCriticalHelper+DataMemberConflictComparer")]
    class ClassDataContract_ClassDataContractCriticalHelper_DataMemberConflictComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IComparer_1<crate::System::Runtime::Serialization::ClassDataContract_ClassDataContractCriticalHelper_Member>,
        }
        methods {
            inst fn Compare(x: crate::System::Runtime::Serialization::ClassDataContract_ClassDataContractCriticalHelper_Member, y: crate::System::Runtime::Serialization::ClassDataContract_ClassDataContractCriticalHelper_Member) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+ClassDataContract+ClassDataContractCriticalHelper+Member"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ClassDataContract/ClassDataContractCriticalHelper/Member", feature = "System+Runtime+Serialization+ClassDataContract+ClassDataContractCriticalHelper+Member")]
    struct ClassDataContract_ClassDataContractCriticalHelper_Member {
        fields {
            pub member: __il::Gc<crate::System::Runtime::Serialization::DataMember>,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub baseTypeIndex: i32,
        }
        methods {
            inst fn _ctor(member: __il::Gc<crate::System::Runtime::Serialization::DataMember>, ns: __il::Gc<__il::Il2CppString>, baseTypeIndex: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ClassDataContract+DataMemberComparer")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ClassDataContract/DataMemberComparer", feature = "System+Runtime+Serialization+ClassDataContract+DataMemberComparer")]
    class ClassDataContract_DataMemberComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IComparer_1<__il::Gc<crate::System::Runtime::Serialization::DataMember>>,
        }
        methods {
            inst fn Compare(x: __il::Gc<crate::System::Runtime::Serialization::DataMember>, y: __il::Gc<crate::System::Runtime::Serialization::DataMember>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
