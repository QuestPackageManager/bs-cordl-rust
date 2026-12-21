use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+WriteObjectInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "WriteObjectInfo", feature = "System+Runtime+Serialization+Formatters+Binary+WriteObjectInfo")]
    class WriteObjectInfo: __il::Il2CppObject {
        fields {
            pub objectInfoId: i32,
            pub obj: __il::Gc<__il::Il2CppObject>,
            pub objectType: __il::Gc<crate::System::Type>,
            pub isSi: bool,
            pub isNamed: bool,
            pub isTyped: bool,
            pub isArray: bool,
            pub si: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>,
            pub cache: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoCache>,
            pub memberData: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub serializationSurrogate: __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>,
            pub context: crate::System::Runtime::Serialization::StreamingContext,
            pub serObjectInfoInit: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoInit>,
            pub objectId: i64,
            pub assemId: i64,
            pub binderTypeName: __il::Gc<__il::Il2CppString>,
            pub binderAssemblyString: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn CheckTypeForwardedFrom(cache: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoCache>, objectType: __il::Gc<crate::System::Type>, binderAssemblyString: __il::Gc<__il::Il2CppString>);
            inst fn GetAssemblyString() -> __il::Gc<__il::Il2CppString>;
            inst fn GetMemberInfo(outMemberNames: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>, outMemberTypes: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>>, outMemberData: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>>);
            inst fn GetMemberType(objMember: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Type>;
            static fn GetObjectInfo(serObjectInfoInit: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoInit>) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>;
            inst fn GetTypeFullName() -> __il::Gc<__il::Il2CppString>;
            inst fn InitMemberInfo();
            inst fn InitNoMembers();
            inst fn InitSerialize_Il2CppObject_ObjectWriter_SerializationBinder0(obj: __il::Gc<__il::Il2CppObject>, surrogateSelector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext, serObjectInfoInit: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoInit>, converter: __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>, objectWriter: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectWriter>, binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>) = "InitSerialize";
            inst fn InitSerialize_Type_SerializationBinder1(objectType: __il::Gc<crate::System::Type>, surrogateSelector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext, serObjectInfoInit: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoInit>, converter: __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>, binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>) = "InitSerialize";
            inst fn InitSiWrite();
            inst fn InternalInit();
            inst fn InvokeSerializationBinder(binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>);
            ctor fn New();
            inst fn ObjectEnd();
            static fn PutObjectInfo(serObjectInfoInit: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoInit>, objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>);
            static fn Serialize_Il2CppObject_ObjectWriter_SerializationBinder0(obj: __il::Gc<__il::Il2CppObject>, surrogateSelector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext, serObjectInfoInit: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoInit>, converter: __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>, objectWriter: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ObjectWriter>, binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo> = "Serialize";
            static fn Serialize_Type_SerializationBinder1(objectType: __il::Gc<crate::System::Type>, surrogateSelector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext, serObjectInfoInit: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoInit>, converter: __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>, binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo> = "Serialize";
            inst fn _ctor() = ".ctor";
        }
    }
}
