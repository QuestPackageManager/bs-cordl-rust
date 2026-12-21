use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+ObjectReader")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "ObjectReader", feature = "System+Runtime+Serialization+Formatters+Binary+ObjectReader")]
    class ObjectReader: __il::Il2CppObject {
        fields {
            pub m_stream: __il::Gc<crate::System::IO::Stream>,
            pub m_surrogates: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>,
            pub m_context: crate::System::Runtime::Serialization::StreamingContext,
            pub m_objectManager: __il::Gc<crate::System::Runtime::Serialization::ObjectManager>,
            pub formatterEnums: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::InternalFE>,
            pub m_binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>,
            pub topId: i64,
            pub bSimpleAssembly: bool,
            pub handlerObject: __il::Gc<__il::Il2CppObject>,
            pub m_topObject: __il::Gc<__il::Il2CppObject>,
            pub headers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::Remoting::Messaging::Header>>>,
            pub handler: __il::Gc<crate::System::Runtime::Remoting::Messaging::HeaderHandler>,
            pub serObjectInfoInit: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerObjectInfoInit>,
            pub m_formatterConverter: __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>,
            pub stack: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerStack>,
            pub valueFixupStack: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerStack>,
            pub crossAppDomainArray: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub bFullDeserialization: bool,
            pub bOldFormatDetected: bool,
            pub valTypeObjectIdTable: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::IntSizedArray>,
            pub typeCache: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::NameCache>,
            pub previousAssemblyString: __il::Gc<__il::Il2CppString>,
            pub previousName: __il::Gc<__il::Il2CppString>,
            pub previousType: __il::Gc<crate::System::Type>,
        }
        types {
            #[cfg(feature = "System+Runtime+Serialization+Formatters+Binary+ObjectReader+TopLevelAssemblyTypeResolver")]
            pub TopLevelAssemblyTypeResolver = crate::System::Runtime::Serialization::Formatters::Binary::ObjectReader_TopLevelAssemblyTypeResolver;
            #[cfg(feature = "System+Runtime+Serialization+Formatters+Binary+ObjectReader+TypeNAssembly")]
            pub TypeNAssembly = crate::System::Runtime::Serialization::Formatters::Binary::ObjectReader_TypeNAssembly;
        }
        methods {
            inst fn Bind(assemblyString: __il::Gc<__il::Il2CppString>, typeString: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            inst fn CheckSerializable(t: __il::Gc<crate::System::Type>);
            static fn CheckTypeForwardedTo(sourceAssembly: __il::Gc<crate::System::Reflection::Assembly>, destAssembly: __il::Gc<crate::System::Reflection::Assembly>, resolvedType: __il::Gc<crate::System::Type>);
            inst fn CreateReadObjectInfo_Il2CppArray_Il2CppArray1(objectType: __il::Gc<crate::System::Type>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, memberTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ReadObjectInfo> = "CreateReadObjectInfo";
            inst fn CreateReadObjectInfo_Type0(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ReadObjectInfo> = "CreateReadObjectInfo";
            inst fn CrossAppDomainArray(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn Deserialize(handler: __il::Gc<crate::System::Runtime::Remoting::Messaging::HeaderHandler>, serParser: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::__BinaryParser>, fCheck: bool) -> __il::Gc<__il::Il2CppObject>;
            inst fn FastBindToType(assemblyName: __il::Gc<__il::Il2CppString>, typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            inst fn GetId(objectId: i64) -> i64;
            static fn GetSimplyNamedTypeFromAssembly(assm: __il::Gc<crate::System::Reflection::Assembly>, typeName: __il::Gc<__il::Il2CppString>, _cordl_type: __il::ByRefMut<__il::Gc<crate::System::Type>>);
            inst fn GetType(assemblyInfo: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::BinaryAssemblyInfo>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            inst fn HasSurrogate(t: __il::Gc<crate::System::Type>) -> bool;
            inst fn InitFullDeserialization();
            ctor fn New(stream: __il::Gc<crate::System::IO::Stream>, selector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext, formatterEnums: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::InternalFE>, binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>);
            inst fn NextRectangleMap(pr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>);
            inst fn Parse(pr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>);
            inst fn ParseArray(pr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>);
            inst fn ParseArrayMember(pr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>);
            inst fn ParseArrayMemberEnd(pr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>);
            inst fn ParseError(processing: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>, onStack: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>);
            inst fn ParseMember(pr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>);
            inst fn ParseMemberEnd(pr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>);
            inst fn ParseObject(pr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>);
            inst fn ParseObjectEnd(pr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>);
            inst fn ParseSerializedStreamHeader(pr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>);
            inst fn ParseSerializedStreamHeaderEnd(pr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>);
            inst fn ParseString(pr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>, parentPr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>);
            inst fn RegisterObject_Il2CppObject_ParseRecord_ParseRecord0(obj: __il::Gc<__il::Il2CppObject>, pr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>, objectPr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>) = "RegisterObject";
            inst fn RegisterObject__cordl_bool1(obj: __il::Gc<__il::Il2CppObject>, pr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>, objectPr: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord>, bIsString: bool) = "RegisterObject";
            static fn ResolveSimpleAssemblyName(assemblyName: __il::Gc<crate::System::Reflection::AssemblyName>) -> __il::Gc<crate::System::Reflection::Assembly>;
            inst fn _ctor(stream: __il::Gc<crate::System::IO::Stream>, selector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext, formatterEnums: __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::InternalFE>, binder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>) = ".ctor";
            inst fn get_TopObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_ValueFixupStack() -> __il::Gc<crate::System::Runtime::Serialization::Formatters::Binary::SerStack>;
            inst fn set_TopObject(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+ObjectReader+TopLevelAssemblyTypeResolver"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "ObjectReader/TopLevelAssemblyTypeResolver", feature = "System+Runtime+Serialization+Formatters+Binary+ObjectReader+TopLevelAssemblyTypeResolver")]
    class ObjectReader_TopLevelAssemblyTypeResolver: __il::Il2CppObject {
        fields {
            pub m_topLevelAssembly: __il::Gc<crate::System::Reflection::Assembly>,
        }
        methods {
            ctor fn New(topLevelAssembly: __il::Gc<crate::System::Reflection::Assembly>);
            inst fn ResolveType(assembly: __il::Gc<crate::System::Reflection::Assembly>, simpleTypeName: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<crate::System::Type>;
            inst fn _ctor(topLevelAssembly: __il::Gc<crate::System::Reflection::Assembly>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+ObjectReader+TypeNAssembly"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "ObjectReader/TypeNAssembly", feature = "System+Runtime+Serialization+Formatters+Binary+ObjectReader+TypeNAssembly")]
    class ObjectReader_TypeNAssembly: __il::Il2CppObject {
        fields {
            pub _cordl_type: __il::Gc<crate::System::Type>,
            pub assemblyName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
