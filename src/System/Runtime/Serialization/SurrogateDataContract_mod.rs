use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SurrogateDataContract")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SurrogateDataContract", feature = "System+Runtime+Serialization+SurrogateDataContract")]
    class SurrogateDataContract: crate::System::Runtime::Serialization::DataContract {
        fields {
            pub helper: __il::Gc<crate::System::Runtime::Serialization::SurrogateDataContract_SurrogateDataContractCriticalHelper>,
        }
        types {
            #[cfg(feature = "System+Runtime+Serialization+SurrogateDataContract+SurrogateDataContractCriticalHelper")]
            pub SurrogateDataContractCriticalHelper = crate::System::Runtime::Serialization::SurrogateDataContract_SurrogateDataContractCriticalHelper;
        }
        methods {
            static fn GetRealObject(obj: __il::Gc<crate::System::Runtime::Serialization::IObjectReference>, context: crate::System::Runtime::Serialization::StreamingContext) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetUninitializedObject(objType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, serializationSurrogate: __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>);
            virtual(6) fn ReadXmlValue(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>) -> __il::Gc<__il::Il2CppObject>;
            inst fn SerializationSurrogateGetObjectData(obj: __il::Gc<__il::Il2CppObject>, serInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn SerializationSurrogateSetObjectData(obj: __il::Gc<__il::Il2CppObject>, serInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn WriteXmlValue(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, serializationSurrogate: __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>) = ".ctor";
            inst fn get_SerializationSurrogate() -> __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+SurrogateDataContract+SurrogateDataContractCriticalHelper"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SurrogateDataContract/SurrogateDataContractCriticalHelper", feature = "System+Runtime+Serialization+SurrogateDataContract+SurrogateDataContractCriticalHelper")]
    class SurrogateDataContract_SurrogateDataContractCriticalHelper: crate::System::Runtime::Serialization::DataContract_DataContractCriticalHelper {
        fields {
            pub serializationSurrogate: __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, serializationSurrogate: __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, serializationSurrogate: __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>) = ".ctor";
            inst fn get_SerializationSurrogate() -> __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>;
        }
    }
}
