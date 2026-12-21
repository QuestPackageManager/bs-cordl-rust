use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+ObjectWriter")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "ObjectWriter", feature = "System+Runtime+Serialization+Formatters+Binary+ObjectWriter")]
    class ObjectWriter: __il::Il2CppObject {
        fields {
            pub m_objectQueue: __il::Gc<crate::System::Collections::Queue>,
            pub m_idGenerator: __il::Gc<crate::System::Runtime::Serialization::ObjectIDGenerator>,
            pub m_currentId: i32,
            pub m_surrogates: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>,
            pub m_context: crate::System::Runtime::Serialization::StreamingContext,
            pub serWriter: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>,
            pub m_objectManager: __il::Gc<crate::System::Runtime::Serialization::SerializationObjectManager>,
            pub topId: i64,
            pub topName: __il::Gc<__il::Il2CppString>,
            pub headers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::Remoting::Messaging::Header>>>,
            pub formatterEnums: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::InternalFE>,
            pub m_binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>,
            pub serObjectInfoInit: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoInit>,
            pub m_formatterConverter: __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>,
            pub crossAppDomainArray: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub previousObj: __il::Gc<__il::Il2CppObject>,
            pub previousId: i64,
            pub previousType: __il::Gc<crate::System::Type>,
            pub previousCode: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE,
            pub assemblyToIdTable: __il::Gc<crate::System::Collections::Hashtable>,
            pub niPool: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerStack>,
        }
        methods {
            inst fn CheckForNull(objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>, memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, typeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, data: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn CheckTypeFormat(test: crate::System::Runtime::Serialization::Formatters::FormatterTypeStyle, want: crate::System::Runtime::Serialization::Formatters::FormatterTypeStyle) -> bool;
            inst fn GetAssemblyId(objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>) -> i64;
            inst fn GetNameInfo() -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>;
            inst fn GetNext(objID: __il::ByRefMut<i64>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetType(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Type>;
            inst fn InternalGetId(obj: __il::Gc<__il::Il2CppObject>, assignUniqueIdToValueType: bool, _cordl_type: __il::Gc<crate::System::Type>, isNew: __il::ByRefMut<bool>) -> i64;
            inst fn MemberToNameInfo(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>;
            ctor fn New(selector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext, formatterEnums: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::InternalFE>, binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>);
            inst fn PutNameInfo(nameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>);
            inst fn Schedule_Il2CppObject__cordl_bool_Type0(obj: __il::Gc<__il::Il2CppObject>, assignUniqueIdToValueType: bool, _cordl_type: __il::Gc<crate::System::Type>) -> i64 = "Schedule";
            inst fn Schedule_WriteObjectInfo1(obj: __il::Gc<__il::Il2CppObject>, assignUniqueIdToValueType: bool, _cordl_type: __il::Gc<crate::System::Type>, objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>) -> i64 = "Schedule";
            inst fn Serialize(graph: __il::Gc<__il::Il2CppObject>, inHeaders: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::Remoting::Messaging::Header>>>, serWriter: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryWriter>, fCheck: bool);
            inst fn ToCode(_cordl_type: __il::Gc<crate::System::Type>) -> crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE;
            inst fn TypeToNameInfo_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo> = "TypeToNameInfo";
            inst fn TypeToNameInfo_Type_NameInfo4(_cordl_type: __il::Gc<crate::System::Type>, nameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>) = "TypeToNameInfo";
            inst fn TypeToNameInfo_Type_WriteObjectInfo_InternalPrimitiveTypeE_NameInfo0(_cordl_type: __il::Gc<crate::System::Type>, objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>, code: crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE, nameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo> = "TypeToNameInfo";
            inst fn TypeToNameInfo_WriteObjectInfo2(objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo> = "TypeToNameInfo";
            inst fn TypeToNameInfo_WriteObjectInfo_NameInfo3(objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>, nameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo> = "TypeToNameInfo";
            inst fn WriteArray(objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>, memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, memberObjectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>);
            inst fn WriteArrayMember(objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>, arrayElemTypeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, data: __il::Gc<__il::Il2CppObject>);
            inst fn WriteKnownValueClass(memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, typeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, data: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn WriteMemberSetup(objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>, memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, typeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, memberName: __il::Gc<__il::Il2CppString>, memberType: __il::Gc<crate::System::Type>, memberData: __il::Gc<__il::Il2CppObject>, memberObjectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>);
            inst fn WriteMembers(memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, memberTypeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, memberData: __il::Gc<__il::Il2CppObject>, objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>, typeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, memberObjectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>);
            inst fn WriteObjectRef(nameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, objectId: i64);
            inst fn WriteRectangle(objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>, rank: i32, maxA: __il::Gc<__il::Il2CppArray<i32>>, array: __il::Gc<crate::System::Array>, arrayElemNameTypeInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, lowerBoundA: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn WriteSerializedStreamHeader(topId: i64, headerId: i64);
            inst fn WriteString(memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, typeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, stringObject: __il::Gc<__il::Il2CppObject>);
            inst fn Write_Il2CppArray_Il2CppArray_Il2CppArray_Il2CppArray1(objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>, memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, typeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, memberTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, memberData: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, memberObjectInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>>>) = "Write";
            inst fn Write_WriteObjectInfo_NameInfo_NameInfo0(objectInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::WriteObjectInfo>, memberNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>, typeNameInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameInfo>) = "Write";
            inst fn _ctor(selector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext, formatterEnums: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::InternalFE>, binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>) = ".ctor";
            inst fn get_ObjectManager() -> __il::Gc<crate::System::Runtime::Serialization::SerializationObjectManager>;
        }
    }
}
