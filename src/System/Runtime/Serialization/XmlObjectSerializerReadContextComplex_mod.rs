use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlObjectSerializerReadContextComplex")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlObjectSerializerReadContextComplex", feature = "System+Runtime+Serialization+XmlObjectSerializerReadContextComplex")]
    class XmlObjectSerializerReadContextComplex: crate::System::Runtime::Serialization::XmlObjectSerializerReadContext, fields_at = 0xb1 {
        fields {
            pub preserveObjectReferences: bool,
            pub dataContractSurrogate: __il::Gc<crate::System::Runtime::Serialization::IDataContractSurrogate>,
            pub mode: crate::System::Runtime::Serialization::SerializationMode,
            pub binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>,
            pub surrogateSelector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>,
            pub assemblyFormat: crate::System::Runtime::Serialization::Formatters::FormatterAssemblyStyle,
            pub surrogateDataContracts: __il::Gc<crate::System::Collections::Hashtable>,
        }
        types {
            #[cfg(feature = "System+Runtime+Serialization+XmlObjectSerializerReadContextComplex+TopLevelAssemblyTypeResolver")]
            pub TopLevelAssemblyTypeResolver = crate::System::Runtime::Serialization::XmlObjectSerializerReadContextComplex_TopLevelAssemblyTypeResolver;
            #[cfg(feature = "System+Runtime+Serialization+XmlObjectSerializerReadContextComplex+XmlObjectDataContractTypeInfo")]
            pub XmlObjectDataContractTypeInfo = crate::System::Runtime::Serialization::XmlObjectSerializerReadContextComplex_XmlObjectDataContractTypeInfo;
            #[cfg(feature = "System+Runtime+Serialization+XmlObjectSerializerReadContextComplex+XmlObjectDataContractTypeKey")]
            pub XmlObjectDataContractTypeKey = crate::System::Runtime::Serialization::XmlObjectSerializerReadContextComplex_XmlObjectDataContractTypeKey;
        }
        methods {
            virtual(10) fn CheckIfTypeSerializable(memberType: __il::Gc<crate::System::Type>, isMemberTypeSerializable: bool);
            inst fn CheckIfTypeSerializableForSharedTypeMode(memberType: __il::Gc<crate::System::Type>) -> bool;
            static fn CheckTypeForwardedTo(sourceAssembly: __il::Gc<crate::System::Reflection::Assembly>, destinationAssembly: __il::Gc<crate::System::Reflection::Assembly>, resolvedType: __il::Gc<crate::System::Type>);
            virtual(17) fn GetArraySize() -> i32;
            virtual(7) fn GetDataContract_RuntimeTypeHandle_Type1(typeHandle: crate::System::RuntimeTypeHandle, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetDataContract";
            virtual(9) fn GetDataContract_i32_RuntimeTypeHandle0(id: i32, typeHandle: crate::System::RuntimeTypeHandle) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetDataContract";
            virtual(11) fn GetSurrogatedType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            inst fn InternalDeserializeInSharedTypeMode(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, declaredTypeID: i32, declaredType: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn InternalDeserializeWithSurrogate(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, declaredType: __il::Gc<crate::System::Type>, surrogateDataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            virtual(15) fn InternalDeserialize_Type_DataContract_Il2CppString2(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, declaredType: __il::Gc<crate::System::Type>, dataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "InternalDeserialize";
            virtual(14) fn InternalDeserialize_Type_Il2CppString1(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, declaredType: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "InternalDeserialize";
            virtual(13) fn InternalDeserialize_i32_RuntimeTypeHandle_Il2CppString0(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, declaredTypeID: i32, declaredTypeHandle: crate::System::RuntimeTypeHandle, name: __il::Gc<__il::Il2CppString>, ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "InternalDeserialize";
            ctor fn New(serializer: __il::Gc<crate::System::Runtime::Serialization::DataContractSerializer>, rootTypeDataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>);
            virtual(18) fn ResolveDataContractFromTypeName() -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            inst fn ResolveDataContractInSharedTypeMode(assemblyName: __il::Gc<__il::Il2CppString>, typeName: __il::Gc<__il::Il2CppString>, assembly: __il::ByRefMut<__il::Gc<crate::System::Reflection::Assembly>>, _cordl_type: __il::ByRefMut<__il::Gc<crate::System::Type>>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            inst fn ResolveDataContractTypeInSharedTypeMode(assemblyName: __il::Gc<__il::Il2CppString>, typeName: __il::Gc<__il::Il2CppString>, assembly: __il::ByRefMut<__il::Gc<crate::System::Reflection::Assembly>>) -> __il::Gc<crate::System::Type>;
            static fn ResolveSimpleAssemblyName_AssemblyName0(assemblyName: __il::Gc<crate::System::Reflection::AssemblyName>) -> __il::Gc<crate::System::Reflection::Assembly> = "ResolveSimpleAssemblyName";
            static fn ResolveSimpleAssemblyName_Il2CppString1(assemblyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Reflection::Assembly> = "ResolveSimpleAssemblyName";
            inst fn _ctor(serializer: __il::Gc<crate::System::Runtime::Serialization::DataContractSerializer>, rootTypeDataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) = ".ctor";
            virtual(4) fn get_Mode() -> crate::System::Runtime::Serialization::SerializationMode;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+XmlObjectSerializerReadContextComplex+TopLevelAssemblyTypeResolver"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlObjectSerializerReadContextComplex/TopLevelAssemblyTypeResolver", feature = "System+Runtime+Serialization+XmlObjectSerializerReadContextComplex+TopLevelAssemblyTypeResolver")]
    class XmlObjectSerializerReadContextComplex_TopLevelAssemblyTypeResolver: __il::Il2CppObject {
        fields {
            pub topLevelAssembly: __il::Gc<crate::System::Reflection::Assembly>,
        }
        methods {
            ctor fn New(topLevelAssembly: __il::Gc<crate::System::Reflection::Assembly>);
            inst fn ResolveType(assembly: __il::Gc<crate::System::Reflection::Assembly>, simpleTypeName: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<crate::System::Type>;
            inst fn _ctor(topLevelAssembly: __il::Gc<crate::System::Reflection::Assembly>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+XmlObjectSerializerReadContextComplex+XmlObjectDataContractTypeInfo"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlObjectSerializerReadContextComplex/XmlObjectDataContractTypeInfo", feature = "System+Runtime+Serialization+XmlObjectSerializerReadContextComplex+XmlObjectDataContractTypeInfo")]
    class XmlObjectSerializerReadContextComplex_XmlObjectDataContractTypeInfo: __il::Il2CppObject {
        fields {
            pub assembly: __il::Gc<crate::System::Reflection::Assembly>,
            pub _cordl_type: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(assembly: __il::Gc<crate::System::Reflection::Assembly>, _cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(assembly: __il::Gc<crate::System::Reflection::Assembly>, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_Assembly() -> __il::Gc<crate::System::Reflection::Assembly>;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+XmlObjectSerializerReadContextComplex+XmlObjectDataContractTypeKey"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlObjectSerializerReadContextComplex/XmlObjectDataContractTypeKey", feature = "System+Runtime+Serialization+XmlObjectSerializerReadContextComplex+XmlObjectDataContractTypeKey")]
    class XmlObjectSerializerReadContextComplex_XmlObjectDataContractTypeKey: __il::Il2CppObject {
        fields {
            pub assemblyName: __il::Gc<__il::Il2CppString>,
            pub typeName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(assemblyName: __il::Gc<__il::Il2CppString>, typeName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(assemblyName: __il::Gc<__il::Il2CppString>, typeName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
