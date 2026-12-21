use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+BinaryFormatter")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "BinaryFormatter", feature = "System+Runtime+Serialization+Formatters+Binary+BinaryFormatter")]
    class BinaryFormatter: __il::Il2CppObject {
        fields {
            pub m_surrogates: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>,
            pub m_context: crate::System::Runtime::Serialization::StreamingContext,
            pub m_binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>,
            pub m_typeFormat: crate::System::Runtime::Serialization::Formatters::FormatterTypeStyle,
            pub m_assemblyFormat: crate::System::Runtime::Serialization::Formatters::FormatterAssemblyStyle,
            pub m_securityLevel: crate::System::Runtime::Serialization::Formatters::TypeFilterLevel,
            pub m_crossAppDomainArray: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn Deserialize_HeaderHandler2(serializationStream: __il::Gc<crate::System::IO::Stream>, handler: __il::Gc<crate::System::Runtime::Remoting::Messaging::HeaderHandler>) -> __il::Gc<__il::Il2CppObject> = "Deserialize";
            inst fn Deserialize_HeaderHandler__cordl_bool1(serializationStream: __il::Gc<crate::System::IO::Stream>, handler: __il::Gc<crate::System::Runtime::Remoting::Messaging::HeaderHandler>, fCheck: bool) -> __il::Gc<__il::Il2CppObject> = "Deserialize";
            inst fn Deserialize_Stream0(serializationStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<__il::Il2CppObject> = "Deserialize";
            static fn GetTypeInformation(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::TypeInformation>;
            ctor fn New_0();
            ctor fn New_ISurrogateSelector_StreamingContext1(selector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn Serialize_Il2CppArray1(serializationStream: __il::Gc<crate::System::IO::Stream>, graph: __il::Gc<__il::Il2CppObject>, headers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::Remoting::Messaging::Header>>>) = "Serialize";
            inst fn Serialize_Il2CppArray__cordl_bool2(serializationStream: __il::Gc<crate::System::IO::Stream>, graph: __il::Gc<__il::Il2CppObject>, headers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::Remoting::Messaging::Header>>>, fCheck: bool) = "Serialize";
            inst fn Serialize_Stream_Il2CppObject0(serializationStream: __il::Gc<crate::System::IO::Stream>, graph: __il::Gc<__il::Il2CppObject>) = "Serialize";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ISurrogateSelector_StreamingContext1(selector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn set_AssemblyFormat(value: crate::System::Runtime::Serialization::Formatters::FormatterAssemblyStyle);
            inst fn set_Binder(value: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>);
            inst fn set_SurrogateSelector(value: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>);
        }
    }
}
