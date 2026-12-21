use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+ReadObjectInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "ReadObjectInfo", feature = "System+Runtime+Serialization+Formatters+Binary+ReadObjectInfo")]
    class ReadObjectInfo: __il::Il2CppObject {
        fields {
            pub objectInfoId: i32,
            pub objectType: __il::Gc<crate::System::Type>,
            pub objectManager: __il::Gc<crate::System::Runtime::Serialization::ObjectManager>,
            pub count: i32,
            pub isSi: bool,
            pub isNamed: bool,
            pub isTyped: bool,
            pub bSimpleAssembly: bool,
            pub cache: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoCache>,
            pub wireMemberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub wireMemberTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub lastPosition: i32,
            pub serializationSurrogate: __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>,
            pub context: crate::System::Runtime::Serialization::StreamingContext,
            pub memberTypesList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>,
            pub serObjectInfoInit: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoInit>,
            pub formatterConverter: __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>,
        }
        methods {
            inst fn AddValue(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>, si: __il::ByRefMut<__il::Gc<crate::System::Runtime::Serialization::SerializationInfo>>, memberData: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>>);
            static fn Create_ISurrogateSelector_StreamingContext_ObjectManager_SerObjectInfoInit_IFormatterConverter__cordl_bool0(objectType: __il::Gc<crate::System::Type>, surrogateSelector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext, objectManager: __il::Gc<crate::System::Runtime::Serialization::ObjectManager>, serObjectInfoInit: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoInit>, converter: __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>, bSimpleAssembly: bool) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ReadObjectInfo> = "Create";
            static fn Create_Il2CppArray_Il2CppArray_ISurrogateSelector_StreamingContext_ObjectManager_SerObjectInfoInit_IFormatterConverter__cordl_bool1(objectType: __il::Gc<crate::System::Type>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, memberTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, surrogateSelector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext, objectManager: __il::Gc<crate::System::Runtime::Serialization::ObjectManager>, serObjectInfoInit: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoInit>, converter: __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>, bSimpleAssembly: bool) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ReadObjectInfo> = "Create";
            inst fn GetMemberInfo(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Reflection::MemberInfo>;
            inst fn GetMemberType(objMember: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Type>;
            inst fn GetMemberTypes(inMemberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, objectType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            static fn GetObjectInfo(serObjectInfoInit: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoInit>) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ReadObjectInfo>;
            inst fn GetType(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            inst fn InitDataStore(si: __il::ByRefMut<__il::Gc<crate::System::Runtime::Serialization::SerializationInfo>>, memberData: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>>);
            inst fn InitMemberInfo();
            inst fn InitNoMembers();
            inst fn InitReadConstructor(objectType: __il::Gc<crate::System::Type>, surrogateSelector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn InitSiRead();
            inst fn Init_ISurrogateSelector_StreamingContext_ObjectManager_SerObjectInfoInit_IFormatterConverter__cordl_bool0(objectType: __il::Gc<crate::System::Type>, surrogateSelector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext, objectManager: __il::Gc<crate::System::Runtime::Serialization::ObjectManager>, serObjectInfoInit: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoInit>, converter: __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>, bSimpleAssembly: bool) = "Init";
            inst fn Init_Il2CppArray_Il2CppArray_ISurrogateSelector_StreamingContext_ObjectManager_SerObjectInfoInit_IFormatterConverter__cordl_bool1(objectType: __il::Gc<crate::System::Type>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, memberTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, surrogateSelector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext, objectManager: __il::Gc<crate::System::Runtime::Serialization::ObjectManager>, serObjectInfoInit: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoInit>, converter: __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>, bSimpleAssembly: bool) = "Init";
            ctor fn New();
            inst fn ObjectEnd();
            inst fn PopulateObjectMembers(obj: __il::Gc<__il::Il2CppObject>, memberData: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn Position(name: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn PrepareForReuse();
            inst fn RecordFixup(objectId: i64, name: __il::Gc<__il::Il2CppString>, idRef: i64);
            inst fn _ctor() = ".ctor";
        }
    }
}
