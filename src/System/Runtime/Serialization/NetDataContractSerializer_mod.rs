use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+NetDataContractSerializer")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "NetDataContractSerializer", feature = "System+Runtime+Serialization+NetDataContractSerializer")]
    class NetDataContractSerializer: crate::System::Runtime::Serialization::XmlObjectSerializer {
        fields {
            pub context: crate::System::Runtime::Serialization::StreamingContext,
            pub binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>,
            pub surrogateSelector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>,
            pub maxItemsInObjectGraph: i32,
            pub ignoreExtensionDataObject: bool,
        }
        methods {
            static fn GetDataContractFromSurrogateSelector(surrogateSelector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext, typeHandle: crate::System::RuntimeTypeHandle, _cordl_type: __il::Gc<crate::System::Type>, surrogateDataContracts: __il::ByRefMut<__il::Gc<crate::System::Collections::Hashtable>>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            static fn GetSurrogate(_cordl_type: __il::Gc<crate::System::Type>, surrogateSelector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext) -> __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>;
            static fn GetTypeInformation(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::TypeInformation>;
            static fn IsAssemblyNameForwardingSafe(originalAssemblyName: __il::Gc<__il::Il2CppString>, newAssemblyName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsPublicKeyTokenForwardingSafe(sourceToken: __il::Gc<__il::Il2CppArray<u8>>, destinationToken: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            virtual(21) fn ReadObject(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, verifyObjectName: bool) -> __il::Gc<__il::Il2CppObject>;
            static fn WriteClrTypeInfo_DataContract_SerializationBinder0(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>) = "WriteClrTypeInfo";
            static fn WriteClrTypeInfo_Il2CppString_Il2CppString3(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, clrTypeName: __il::Gc<__il::Il2CppString>, clrAssemblyName: __il::Gc<__il::Il2CppString>) = "WriteClrTypeInfo";
            static fn WriteClrTypeInfo_Type_SerializationBinder_Il2CppString_Il2CppString1(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataContractType: __il::Gc<crate::System::Type>, binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>, defaultClrTypeName: __il::Gc<__il::Il2CppString>, defaultClrAssemblyName: __il::Gc<__il::Il2CppString>) = "WriteClrTypeInfo";
            static fn WriteClrTypeInfo_Type_SerializationBinder_SerializationInfo2(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, dataContractType: __il::Gc<crate::System::Type>, binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>, serInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>) = "WriteClrTypeInfo";
            virtual(6) fn WriteEndObject(writer: __il::Gc<crate::System::Xml::XmlDictionaryWriter>);
            virtual(5) fn WriteObjectContent(writer: __il::Gc<crate::System::Xml::XmlDictionaryWriter>, graph: __il::Gc<__il::Il2CppObject>);
            virtual(4) fn WriteStartObject(writer: __il::Gc<crate::System::Xml::XmlDictionaryWriter>, graph: __il::Gc<__il::Il2CppObject>);
            inst fn get_Binder() -> __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>;
            inst fn get_Context() -> crate::System::Runtime::Serialization::StreamingContext;
            inst fn get_IgnoreExtensionDataObject() -> bool;
            inst fn get_MaxItemsInObjectGraph() -> i32;
            inst fn get_SurrogateSelector() -> __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>;
            static fn get_UnsafeTypeForwardingEnabled() -> bool;
        }
    }
}
