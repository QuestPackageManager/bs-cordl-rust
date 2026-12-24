use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+DataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "DataContract", feature = "System+Runtime+Serialization+DataContract")]
    class DataContract: __il::Il2CppObject, contract = DataContract_Methods {
        fields {
            pub name: __il::Gc<crate::System::Xml::XmlDictionaryString>,
            pub ns: __il::Gc<crate::System::Xml::XmlDictionaryString>,
            pub helper: __il::Gc<crate::System::Runtime::Serialization::DataContract_DataContractCriticalHelper>,
        }
        types {
            #[cfg(feature = "System+Runtime+Serialization+DataContract+DataContractCriticalHelper")]
            pub DataContractCriticalHelper = crate::System::Runtime::Serialization::DataContract_DataContractCriticalHelper;
        }
        methods {
            static fn CheckAndAdd(_cordl_type: __il::Gc<crate::System::Type>, typesChecked: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::System::Type>>>, nameToDataContractTable: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>>);
            static fn CheckExplicitDataContractNamespaceUri(dataContractNs: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>);
            static fn CreateQualifiedName(localName: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            static fn EncodeLocalName(localName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(19) fn Equals_Dictionary_2_1(other: __il::Gc<__il::Il2CppObject>, checkedContracts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Runtime::Serialization::DataContractPairKey>, __il::Gc<__il::Il2CppObject>>>) -> bool = "Equals";
            inst fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            static fn ExpandGenericParameters_IGenericNameProvider1(format: __il::Gc<__il::Il2CppString>, genericNameProvider: __il::Gc<crate::System::Runtime::Serialization::IGenericNameProvider>) -> __il::Gc<__il::Il2CppString> = "ExpandGenericParameters";
            static fn ExpandGenericParameters_Type0(format: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString> = "ExpandGenericParameters";
            static fn GetArrayPrefix(itemType: __il::ByRefMut<__il::Gc<crate::System::Type>>) -> __il::Gc<__il::Il2CppString>;
            static fn GetBuiltInDataContract_Il2CppString2(typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetBuiltInDataContract";
            static fn GetBuiltInDataContract_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetBuiltInDataContract";
            static fn GetBuiltInDataContract_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetBuiltInDataContract";
            static fn GetClrAssemblyName(_cordl_type: __il::Gc<crate::System::Type>, hasTypeForwardedFrom: __il::ByRefMut<bool>) -> __il::Gc<__il::Il2CppString>;
            static fn GetClrNameAndNamespace(fullTypeName: __il::Gc<__il::Il2CppString>, localName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, ns: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            static fn GetClrTypeFullName(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            static fn GetClrTypeFullNameForArray(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            static fn GetClrTypeFullNameForNonArrayTypes(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            static fn GetClrTypeFullNameUsingTypeForwardedFromAttribute(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            static fn GetClrTypeString(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            static fn GetCollectionNamespace(elementNs: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetCollectionStableName_ByRefMut0(_cordl_type: __il::Gc<crate::System::Type>, itemType: __il::Gc<crate::System::Type>, collectionContractAttribute: __il::ByRefMut<__il::Gc<crate::System::Runtime::Serialization::CollectionDataContractAttribute>>) -> __il::Gc<crate::System::Xml::XmlQualifiedName> = "GetCollectionStableName";
            static fn GetCollectionStableName_Dictionary_2_ByRefMut1(_cordl_type: __il::Gc<crate::System::Type>, itemType: __il::Gc<crate::System::Type>, previousCollectionTypes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<__il::Il2CppObject>>>, collectionContractAttribute: __il::ByRefMut<__il::Gc<crate::System::Runtime::Serialization::CollectionDataContractAttribute>>) -> __il::Gc<crate::System::Xml::XmlQualifiedName> = "GetCollectionStableName";
            static fn GetDCTypeStableName(_cordl_type: __il::Gc<crate::System::Type>, dataContractAttribute: __il::Gc<crate::System::Runtime::Serialization::DataContractAttribute>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            static fn GetDataContractForInitialization(id: i32) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            static fn GetDataContractNameForGenericName(typeName: __il::Gc<__il::Il2CppString>, localName: __il::Gc<crate::System::Text::StringBuilder>) -> __il::Gc<crate::System::Collections::Generic::IList_1<i32>>;
            static fn GetDataContractSkipValidation(id: i32, typeHandle: crate::System::RuntimeTypeHandle, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            static fn GetDataContract_RuntimeTypeHandle_Type_SerializationMode1(typeHandle: crate::System::RuntimeTypeHandle, _cordl_type: __il::Gc<crate::System::Type>, mode: crate::System::Runtime::Serialization::SerializationMode) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetDataContract";
            static fn GetDataContract_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetDataContract";
            static fn GetDataContract_i32_RuntimeTypeHandle_SerializationMode2(id: i32, typeHandle: crate::System::RuntimeTypeHandle, mode: crate::System::Runtime::Serialization::SerializationMode) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetDataContract";
            static fn GetDefaultDataContractNamespace(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            static fn GetDefaultStableLocalName(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            static fn GetDefaultStableName_CodeTypeReference_ByRefMut_ByRefMut2(typeReference: __il::Gc<crate::System::Runtime::Serialization::CodeTypeReference>, localName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, ns: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) = "GetDefaultStableName";
            static fn GetDefaultStableName_Il2CppString_ByRefMut_ByRefMut1(fullTypeName: __il::Gc<__il::Il2CppString>, localName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, ns: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) = "GetDefaultStableName";
            static fn GetDefaultStableName_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Xml::XmlQualifiedName> = "GetDefaultStableName";
            static fn GetDefaultStableNamespace_Il2CppString1(clrNs: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetDefaultStableNamespace";
            static fn GetDefaultStableNamespace_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString> = "GetDefaultStableNamespace";
            static fn GetGetOnlyCollectionDataContract(id: i32, typeHandle: crate::System::RuntimeTypeHandle, _cordl_type: __il::Gc<crate::System::Type>, mode: crate::System::Runtime::Serialization::SerializationMode) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            static fn GetGetOnlyCollectionDataContractSkipValidation(id: i32, typeHandle: crate::System::RuntimeTypeHandle, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            static fn GetGlobalDataContractNamespace(clrNs: __il::Gc<__il::Il2CppString>, customAttribuetProvider: __il::Gc<crate::System::Reflection::ICustomAttributeProvider>) -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetId(typeHandle: crate::System::RuntimeTypeHandle) -> i32;
            static fn GetIdForInitialization(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>) -> i32;
            static fn GetNamespace(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetNamespacesDigest(namespaces: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetNonDCTypeStableName(_cordl_type: __il::Gc<crate::System::Type>, previousCollectionTypes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            static fn GetStableName_ByRefMut1(_cordl_type: __il::Gc<crate::System::Type>, hasDataContract: __il::ByRefMut<bool>) -> __il::Gc<crate::System::Xml::XmlQualifiedName> = "GetStableName";
            static fn GetStableName_Dictionary_2_ByRefMut2(_cordl_type: __il::Gc<crate::System::Type>, previousCollectionTypes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<__il::Il2CppObject>>>, hasDataContract: __il::ByRefMut<bool>) -> __il::Gc<crate::System::Xml::XmlQualifiedName> = "GetStableName";
            static fn GetStableName_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Xml::XmlQualifiedName> = "GetStableName";
            virtual(17) fn GetValidContract_1() -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetValidContract";
            virtual(16) fn GetValidContract_SerializationMode0(mode: crate::System::Runtime::Serialization::SerializationMode) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetValidContract";
            static fn ImportKnownTypeAttributes_Dictionary_2_ByRefMut1(_cordl_type: __il::Gc<crate::System::Type>, typesChecked: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::System::Type>>>, knownDataContracts: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>>) = "ImportKnownTypeAttributes";
            static fn ImportKnownTypeAttributes_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>> = "ImportKnownTypeAttributes";
            static fn IsAlpha(ch: __il::Il2CppChar) -> bool;
            static fn IsAsciiLocalName(localName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsBuiltInNamespace(ns: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsDigit(ch: __il::Il2CppChar) -> bool;
            inst fn IsEqualOrChecked(other: __il::Gc<__il::Il2CppObject>, checkedContracts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Runtime::Serialization::DataContractPairKey>, __il::Gc<__il::Il2CppObject>>>) -> bool;
            static fn IsTypeNullable(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsTypeSerializable_Dictionary_2_1(_cordl_type: __il::Gc<crate::System::Type>, previousCollectionTypes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<__il::Il2CppObject>>>) -> bool = "IsTypeSerializable";
            static fn IsTypeSerializable_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> bool = "IsTypeSerializable";
            virtual(18) fn IsValidContract(mode: crate::System::Runtime::Serialization::SerializationMode) -> bool;
            static fn IsValidNCName(name: __il::Gc<__il::Il2CppString>) -> bool;
            static fn LoadKnownTypesFromConfig(_cordl_type: __il::Gc<crate::System::Type>, typesChecked: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::System::Type>>>, knownDataContracts: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>>);
            ctor fn New(helper: __il::Gc<crate::System::Runtime::Serialization::DataContract_DataContractCriticalHelper>);
            virtual(6) fn ReadXmlValue(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>) -> __il::Gc<__il::Il2CppObject>;
            static fn ThrowInvalidDataContractException(message: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>);
            static fn ThrowTypeNotSerializable(_cordl_type: __il::Gc<crate::System::Type>);
            static fn TryGetBuiltInXmlAndArrayTypeStableName(_cordl_type: __il::Gc<crate::System::Type>, previousCollectionTypes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<__il::Il2CppObject>>>, stableName: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlQualifiedName>>) -> bool;
            static fn TryGetDCAttribute(_cordl_type: __il::Gc<crate::System::Type>, dataContractAttribute: __il::ByRefMut<__il::Gc<crate::System::Runtime::Serialization::DataContractAttribute>>) -> bool;
            static fn UnwrapNullableType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn UnwrapRedundantNullableType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn ValidatePreviousCollectionTypes(collectionType: __il::Gc<crate::System::Type>, itemType: __il::Gc<crate::System::Type>, previousCollectionTypes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<__il::Il2CppObject>>>);
            virtual(15) fn WriteRootElement(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            virtual(5) fn WriteXmlValue(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext>);
            inst fn _ctor(helper: __il::Gc<crate::System::Runtime::Serialization::DataContract_DataContractCriticalHelper>) = ".ctor";
            virtual(13) fn get_CanContainReferences() -> bool;
            virtual(10) fn get_HasRoot() -> bool;
            inst fn get_Helper() -> __il::Gc<crate::System::Runtime::Serialization::DataContract_DataContractCriticalHelper>;
            virtual(4) fn get_IsBuiltInDataContract() -> bool;
            virtual(8) fn get_IsISerializable() -> bool;
            virtual(14) fn get_IsPrimitive() -> bool;
            inst fn get_IsReference() -> bool;
            inst fn get_IsValueType() -> bool;
            virtual(7) fn get_KnownDataContracts() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>;
            inst fn get_Name() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            virtual(9) fn get_Namespace() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            inst fn get_OriginalUnderlyingType() -> __il::Gc<crate::System::Type>;
            inst fn get_StableName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            virtual(11) fn get_TopLevelElementName() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            virtual(12) fn get_TopLevelElementNamespace() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            inst fn get_TypeForInitialization() -> __il::Gc<crate::System::Type>;
            inst fn get_UnderlyingType() -> __il::Gc<crate::System::Type>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Serialization+DataContract+DataContractCriticalHelper")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "DataContract/DataContractCriticalHelper", feature = "System+Runtime+Serialization+DataContract+DataContractCriticalHelper")]
    class DataContract_DataContractCriticalHelper: __il::Il2CppObject {
        fields {
            pub underlyingType: __il::Gc<crate::System::Type>,
            pub originalUnderlyingType: __il::Gc<crate::System::Type>,
            pub isReference: bool,
            pub isValueType: bool,
            pub stableName: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub name: __il::Gc<crate::System::Xml::XmlDictionaryString>,
            pub ns: __il::Gc<crate::System::Xml::XmlDictionaryString>,
            pub typeForInitialization: __il::Gc<crate::System::Type>,
        }
        methods {
            static fn AssignDataContractToId(dataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, id: i32);
            static fn ContractMatches(contract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, cachedContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>) -> bool;
            static fn CreateDataContract(id: i32, typeHandle: crate::System::RuntimeTypeHandle, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            static fn CreateGetOnlyCollectionDataContract(id: i32, typeHandle: crate::System::RuntimeTypeHandle, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            static fn GetBuiltInDataContract_Il2CppString2(typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetBuiltInDataContract";
            static fn GetBuiltInDataContract_Il2CppString_Il2CppString1(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetBuiltInDataContract";
            static fn GetBuiltInDataContract_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetBuiltInDataContract";
            static fn GetClrTypeString(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            static fn GetDataContractAdapterType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn GetDataContractAdapterTypeHandle(typeHandle: crate::System::RuntimeTypeHandle) -> crate::System::RuntimeTypeHandle;
            static fn GetDataContractForInitialization(id: i32) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            static fn GetDataContractOriginalType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn GetDataContractSkipValidation(id: i32, typeHandle: crate::System::RuntimeTypeHandle, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            static fn GetGetOnlyCollectionDataContractSkipValidation(id: i32, typeHandle: crate::System::RuntimeTypeHandle, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            static fn GetId(typeHandle: crate::System::RuntimeTypeHandle) -> i32;
            static fn GetIdForInitialization(classContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>) -> i32;
            static fn GetNamespace(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetNextId() -> __il::Gc<crate::System::Runtime::Serialization::IntRef>;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn SetDataContractName_XmlDictionaryString_XmlDictionaryString1(name: __il::Gc<crate::System::Xml::XmlDictionaryString>, ns: __il::Gc<crate::System::Xml::XmlDictionaryString>) = "SetDataContractName";
            inst fn SetDataContractName_XmlQualifiedName0(stableName: __il::Gc<crate::System::Xml::XmlQualifiedName>) = "SetDataContractName";
            inst fn SetTypeForInitialization(classType: __il::Gc<crate::System::Type>);
            inst fn ThrowInvalidDataContractException_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = "ThrowInvalidDataContractException";
            static fn ThrowInvalidDataContractException_Type0(message: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) = "ThrowInvalidDataContractException";
            static fn TryCreateBuiltInDataContract_Il2CppString_Il2CppString_ByRefMut1(name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>, dataContract: __il::ByRefMut<__il::Gc<crate::System::Runtime::Serialization::DataContract>>) -> bool = "TryCreateBuiltInDataContract";
            static fn TryCreateBuiltInDataContract_Type_ByRefMut0(_cordl_type: __il::Gc<crate::System::Type>, dataContract: __il::ByRefMut<__il::Gc<crate::System::Runtime::Serialization::DataContract>>) -> bool = "TryCreateBuiltInDataContract";
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            virtual(7) fn get_HasRoot() -> bool;
            virtual(4) fn get_IsBuiltInDataContract() -> bool;
            virtual(6) fn get_IsISerializable() -> bool;
            inst fn get_IsReference() -> bool;
            inst fn get_IsValueType() -> bool;
            virtual(5) fn get_KnownDataContracts() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>;
            inst fn get_Name() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            inst fn get_Namespace() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            inst fn get_OriginalUnderlyingType() -> __il::Gc<crate::System::Type>;
            inst fn get_StableName() -> __il::Gc<crate::System::Xml::XmlQualifiedName>;
            virtual(9) fn get_TopLevelElementName() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            virtual(10) fn get_TopLevelElementNamespace() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            inst fn get_TypeForInitialization() -> __il::Gc<crate::System::Type>;
            inst fn get_UnderlyingType() -> __il::Gc<crate::System::Type>;
            virtual(8) fn set_HasRoot(value: bool);
            inst fn set_IsReference(value: bool);
            inst fn set_IsValueType(value: bool);
            inst fn set_Name(value: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn set_Namespace(value: __il::Gc<crate::System::Xml::XmlDictionaryString>);
            inst fn set_StableName(value: __il::Gc<crate::System::Xml::XmlQualifiedName>);
        }
    }
}
