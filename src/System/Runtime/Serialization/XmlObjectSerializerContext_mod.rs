use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlObjectSerializerContext")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlObjectSerializerContext", feature = "System+Runtime+Serialization+XmlObjectSerializerContext")]
    class XmlObjectSerializerContext: __il::Il2CppObject {
        fields {
            pub serializer: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializer>,
            pub rootTypeDataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>,
            pub scopedKnownTypes: crate::System::Runtime::Serialization::ScopedKnownTypes,
            pub serializerKnownDataContracts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>,
            pub isSerializerKnownDataContractsSetExplicit: bool,
            pub serializerKnownTypeList: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Type>>>,
            pub itemCount: i32,
            pub maxItemsInObjectGraph: i32,
            pub streamingContext: crate::System::Runtime::Serialization::StreamingContext,
            pub ignoreExtensionDataObject: bool,
            pub dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>,
            pub knownTypeResolver: __il::Gc<crate::System::Runtime::Serialization::KnownTypeDataContractResolver>,
        }
        methods {
            virtual(10) fn CheckIfTypeSerializable(memberType: __il::Gc<crate::System::Type>, isMemberTypeSerializable: bool);
            inst fn DemandMemberAccessPermission();
            inst fn DemandSerializationFormatterPermission();
            inst fn GetDataContractFromSerializerKnownTypes(qname: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            virtual(8) fn GetDataContractSkipValidation(typeId: i32, typeHandle: crate::System::RuntimeTypeHandle, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            virtual(7) fn GetDataContract_RuntimeTypeHandle_Type1(typeHandle: crate::System::RuntimeTypeHandle, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetDataContract";
            inst fn GetDataContract_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetDataContract";
            virtual(9) fn GetDataContract_i32_RuntimeTypeHandle2(id: i32, typeHandle: crate::System::RuntimeTypeHandle) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "GetDataContract";
            static fn GetDataContractsForKnownTypes(knownTypeList: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>;
            inst fn GetStreamingContext() -> crate::System::Runtime::Serialization::StreamingContext;
            virtual(11) fn GetSurrogatedType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            inst fn IncrementItemCount(count: i32);
            inst fn IsKnownType_Dictionary_2_Type0(dataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, knownDataContracts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>, declaredType: __il::Gc<crate::System::Type>) -> bool = "IsKnownType";
            inst fn IsKnownType_Type1(dataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, declaredType: __il::Gc<crate::System::Type>) -> bool = "IsKnownType";
            ctor fn New_DataContractSerializer_DataContract_DataContractResolver2(serializer: __il::Gc<crate::System::Runtime::Serialization::DataContractSerializer>, rootTypeDataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>);
            ctor fn New_NetDataContractSerializer3(serializer: __il::Gc<crate::System::Runtime::Serialization::NetDataContractSerializer>);
            ctor fn New_XmlObjectSerializer_i32_StreamingContext__cordl_bool1(serializer: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializer>, maxItemsInObjectGraph: i32, streamingContext: crate::System::Runtime::Serialization::StreamingContext, ignoreExtensionDataObject: bool);
            ctor fn New_XmlObjectSerializer_i32_StreamingContext__cordl_bool_DataContractResolver0(serializer: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializer>, maxItemsInObjectGraph: i32, streamingContext: crate::System::Runtime::Serialization::StreamingContext, ignoreExtensionDataObject: bool, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>);
            inst fn ResolveDataContractFromDataContractResolver(typeName: __il::Gc<crate::System::Xml::XmlQualifiedName>, declaredType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            inst fn ResolveDataContractFromKnownTypes_Il2CppString_Il2CppString_DataContract_Type1(typeName: __il::Gc<__il::Il2CppString>, typeNs: __il::Gc<__il::Il2CppString>, memberTypeContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, declaredType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "ResolveDataContractFromKnownTypes";
            inst fn ResolveDataContractFromKnownTypes_XmlQualifiedName0(typeName: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract> = "ResolveDataContractFromKnownTypes";
            virtual(12) fn ResolveDataContractFromRootDataContract(typeQName: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            inst fn ResolveNameFromKnownTypes(typeName: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Type>;
            inst fn _ctor_DataContractSerializer_DataContract_DataContractResolver2(serializer: __il::Gc<crate::System::Runtime::Serialization::DataContractSerializer>, rootTypeDataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) = ".ctor";
            inst fn _ctor_NetDataContractSerializer3(serializer: __il::Gc<crate::System::Runtime::Serialization::NetDataContractSerializer>) = ".ctor";
            inst fn _ctor_XmlObjectSerializer_i32_StreamingContext__cordl_bool1(serializer: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializer>, maxItemsInObjectGraph: i32, streamingContext: crate::System::Runtime::Serialization::StreamingContext, ignoreExtensionDataObject: bool) = ".ctor";
            inst fn _ctor_XmlObjectSerializer_i32_StreamingContext__cordl_bool_DataContractResolver0(serializer: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializer>, maxItemsInObjectGraph: i32, streamingContext: crate::System::Runtime::Serialization::StreamingContext, ignoreExtensionDataObject: bool, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) = ".ctor";
            inst fn get_DataContractResolver() -> __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>;
            inst fn get_IgnoreExtensionDataObject() -> bool;
            static fn get_IncrementItemCountMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(5) fn get_IsGetOnlyCollection() -> bool;
            inst fn get_KnownTypeResolver() -> __il::Gc<crate::System::Runtime::Serialization::KnownTypeDataContractResolver>;
            virtual(4) fn get_Mode() -> crate::System::Runtime::Serialization::SerializationMode;
            inst fn get_RemainingItemCount() -> i32;
            inst fn get_SerializerKnownDataContracts() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>;
            virtual(6) fn set_IsGetOnlyCollection(value: bool);
        }
    }
}
