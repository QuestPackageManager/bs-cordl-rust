use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+DataContractSerializer")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "DataContractSerializer", feature = "System+Runtime+Serialization+DataContractSerializer")]
    class DataContractSerializer: crate::System::Runtime::Serialization::XmlObjectSerializer {
        fields {
            pub rootType: __il::Gc<crate::System::Type>,
            pub rootContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>,
            pub needsContractNsAtRoot: bool,
            pub rootName: __il::Gc<crate::System::Xml::XmlDictionaryString>,
            pub rootNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>,
            pub maxItemsInObjectGraph: i32,
            pub ignoreExtensionDataObject: bool,
            pub preserveObjectReferences: bool,
            pub dataContractSurrogate: __il::Gc<crate::System::Runtime::Serialization::IDataContractSurrogate>,
            pub knownTypeList: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Type>>>,
            pub knownDataContracts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>,
            pub dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>,
            pub serializeReadOnlyTypes: bool,
        }
        methods {
            static fn GetDataContract(declaredTypeContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>, declaredType: __il::Gc<crate::System::Type>, objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            virtual(26) fn GetDeserializeType() -> __il::Gc<crate::System::Type>;
            virtual(25) fn GetSerializeType(graph: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Type>;
            static fn GetSurrogatedType(dataContractSurrogate: __il::Gc<crate::System::Runtime::Serialization::IDataContractSurrogate>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            inst fn Initialize(_cordl_type: __il::Gc<crate::System::Type>, knownTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>, maxItemsInObjectGraph: i32, ignoreExtensionDataObject: bool, preserveObjectReferences: bool, dataContractSurrogate: __il::Gc<crate::System::Runtime::Serialization::IDataContractSurrogate>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>, serializeReadOnlyTypes: bool);
            virtual(24) fn InternalIsStartObject(reader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>) -> bool;
            virtual(23) fn InternalReadObject_DataContractResolver1(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, verifyObjectName: bool, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) -> __il::Gc<__il::Il2CppObject> = "InternalReadObject";
            virtual(22) fn InternalReadObject_XmlReaderDelegator__cordl_bool0(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, verifyObjectName: bool) -> __il::Gc<__il::Il2CppObject> = "InternalReadObject";
            virtual(17) fn InternalWriteEndObject(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>);
            inst fn InternalWriteObjectContent_DataContractResolver1(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, graph: __il::Gc<__il::Il2CppObject>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) = "InternalWriteObjectContent";
            virtual(16) fn InternalWriteObjectContent_XmlWriterDelegator_Il2CppObject0(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, graph: __il::Gc<__il::Il2CppObject>) = "InternalWriteObjectContent";
            virtual(14) fn InternalWriteObject_DataContractResolver1(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, graph: __il::Gc<__il::Il2CppObject>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) = "InternalWriteObject";
            virtual(13) fn InternalWriteObject_XmlWriterDelegator_Il2CppObject0(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, graph: __il::Gc<__il::Il2CppObject>) = "InternalWriteObject";
            virtual(15) fn InternalWriteStartObject(writer: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, graph: __il::Gc<__il::Il2CppObject>);
            ctor fn New_IEnumerable_1_1(_cordl_type: __il::Gc<crate::System::Type>, knownTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>);
            ctor fn New_IEnumerable_1_i32__cordl_bool__cordl_bool_IDataContractSurrogate2(_cordl_type: __il::Gc<crate::System::Type>, knownTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>, maxItemsInObjectGraph: i32, ignoreExtensionDataObject: bool, preserveObjectReferences: bool, dataContractSurrogate: __il::Gc<crate::System::Runtime::Serialization::IDataContractSurrogate>);
            ctor fn New_IEnumerable_1_i32__cordl_bool__cordl_bool_IDataContractSurrogate_DataContractResolver3(_cordl_type: __il::Gc<crate::System::Type>, knownTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>, maxItemsInObjectGraph: i32, ignoreExtensionDataObject: bool, preserveObjectReferences: bool, dataContractSurrogate: __il::Gc<crate::System::Runtime::Serialization::IDataContractSurrogate>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>);
            ctor fn New_Type0(_cordl_type: __il::Gc<crate::System::Type>);
            virtual(21) fn ReadObject_XmlDictionaryReader1(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>, verifyObjectName: bool) -> __il::Gc<__il::Il2CppObject> = "ReadObject";
            virtual(20) fn ReadObject_XmlReader0(reader: __il::Gc<crate::System::Xml::XmlReader>, verifyObjectName: bool) -> __il::Gc<__il::Il2CppObject> = "ReadObject";
            static fn SurrogateToDataContractType(dataContractSurrogate: __il::Gc<crate::System::Runtime::Serialization::IDataContractSurrogate>, oldObj: __il::Gc<__il::Il2CppObject>, surrogatedDeclaredType: __il::Gc<crate::System::Type>, objType: __il::ByRefMut<__il::Gc<crate::System::Type>>) -> __il::Gc<__il::Il2CppObject>;
            virtual(6) fn WriteEndObject_XmlDictionaryWriter1(writer: __il::Gc<crate::System::Xml::XmlDictionaryWriter>) = "WriteEndObject";
            virtual(10) fn WriteEndObject_XmlWriter0(writer: __il::Gc<crate::System::Xml::XmlWriter>) = "WriteEndObject";
            virtual(5) fn WriteObjectContent_XmlDictionaryWriter1(writer: __il::Gc<crate::System::Xml::XmlDictionaryWriter>, graph: __il::Gc<__il::Il2CppObject>) = "WriteObjectContent";
            virtual(9) fn WriteObjectContent_XmlWriter0(writer: __il::Gc<crate::System::Xml::XmlWriter>, graph: __il::Gc<__il::Il2CppObject>) = "WriteObjectContent";
            virtual(4) fn WriteStartObject_XmlDictionaryWriter1(writer: __il::Gc<crate::System::Xml::XmlDictionaryWriter>, graph: __il::Gc<__il::Il2CppObject>) = "WriteStartObject";
            virtual(8) fn WriteStartObject_XmlWriter0(writer: __il::Gc<crate::System::Xml::XmlWriter>, graph: __il::Gc<__il::Il2CppObject>) = "WriteStartObject";
            inst fn _ctor_IEnumerable_1_1(_cordl_type: __il::Gc<crate::System::Type>, knownTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>) = ".ctor";
            inst fn _ctor_IEnumerable_1_i32__cordl_bool__cordl_bool_IDataContractSurrogate2(_cordl_type: __il::Gc<crate::System::Type>, knownTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>, maxItemsInObjectGraph: i32, ignoreExtensionDataObject: bool, preserveObjectReferences: bool, dataContractSurrogate: __il::Gc<crate::System::Runtime::Serialization::IDataContractSurrogate>) = ".ctor";
            inst fn _ctor_IEnumerable_1_i32__cordl_bool__cordl_bool_IDataContractSurrogate_DataContractResolver3(_cordl_type: __il::Gc<crate::System::Type>, knownTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>, maxItemsInObjectGraph: i32, ignoreExtensionDataObject: bool, preserveObjectReferences: bool, dataContractSurrogate: __il::Gc<crate::System::Runtime::Serialization::IDataContractSurrogate>, dataContractResolver: __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>) = ".ctor";
            inst fn _ctor_Type0(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_DataContractResolver() -> __il::Gc<crate::System::Runtime::Serialization::DataContractResolver>;
            inst fn get_DataContractSurrogate() -> __il::Gc<crate::System::Runtime::Serialization::IDataContractSurrogate>;
            inst fn get_IgnoreExtensionDataObject() -> bool;
            virtual(12) fn get_KnownDataContracts() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Runtime::Serialization::DataContract>>>;
            inst fn get_MaxItemsInObjectGraph() -> i32;
            inst fn get_PreserveObjectReferences() -> bool;
            inst fn get_RootContract() -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            inst fn get_SerializeReadOnlyTypes() -> bool;
        }
    }
}
