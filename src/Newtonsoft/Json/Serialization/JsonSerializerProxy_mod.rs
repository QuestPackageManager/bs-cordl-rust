use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonSerializerProxy")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonSerializerProxy", feature = "Newtonsoft+Json+Serialization+JsonSerializerProxy")]
    class JsonSerializerProxy: crate::Newtonsoft::Json::JsonSerializer {
        fields {
            pub _serializerReader: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonSerializerInternalReader>,
            pub _serializerWriter: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonSerializerInternalWriter>,
            pub _serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>,
        }
        methods {
            virtual(66) fn DeserializeInternal(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetInternalSerializer() -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonSerializerInternalBase>;
            ctor fn New_JsonSerializerInternalReader0(serializerReader: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonSerializerInternalReader>);
            ctor fn New_JsonSerializerInternalWriter1(serializerWriter: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonSerializerInternalWriter>);
            virtual(65) fn PopulateInternal(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, target: __il::Gc<__il::Il2CppObject>);
            virtual(67) fn SerializeInternal(jsonWriter: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, rootType: __il::Gc<crate::System::Type>);
            inst fn _ctor_JsonSerializerInternalReader0(serializerReader: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonSerializerInternalReader>) = ".ctor";
            inst fn _ctor_JsonSerializerInternalWriter1(serializerWriter: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonSerializerInternalWriter>) = ".ctor";
            virtual(4) fn add_Error(value: __il::Gc<crate::System::EventHandler_1<__il::Gc<crate::Newtonsoft::Json::Serialization::ErrorEventArgs>>>);
            virtual(8) fn get_Binder() -> __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>;
            virtual(63) fn get_CheckAdditionalContent() -> bool;
            virtual(34) fn get_ConstructorHandling() -> crate::Newtonsoft::Json::ConstructorHandling;
            virtual(41) fn get_Context() -> crate::System::Runtime::Serialization::StreamingContext;
            virtual(39) fn get_ContractResolver() -> __il::Gc<crate::Newtonsoft::Json::Serialization::IContractResolver>;
            virtual(38) fn get_Converters() -> __il::Gc<crate::Newtonsoft::Json::JsonConverterCollection>;
            virtual(59) fn get_Culture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            virtual(45) fn get_DateFormatHandling() -> crate::Newtonsoft::Json::DateFormatHandling;
            virtual(57) fn get_DateFormatString() -> __il::Gc<__il::Il2CppString>;
            virtual(49) fn get_DateParseHandling() -> crate::Newtonsoft::Json::DateParseHandling;
            virtual(47) fn get_DateTimeZoneHandling() -> crate::Newtonsoft::Json::DateTimeZoneHandling;
            virtual(30) fn get_DefaultValueHandling() -> crate::Newtonsoft::Json::DefaultValueHandling;
            virtual(14) fn get_EqualityComparer() -> __il::Gc<crate::System::Collections::IEqualityComparer>;
            virtual(53) fn get_FloatFormatHandling() -> crate::Newtonsoft::Json::FloatFormatHandling;
            virtual(51) fn get_FloatParseHandling() -> crate::Newtonsoft::Json::FloatParseHandling;
            virtual(43) fn get_Formatting() -> crate::Newtonsoft::Json::Formatting;
            virtual(61) fn get_MaxDepth() -> crate::System::Nullable_1<i32>;
            virtual(36) fn get_MetadataPropertyHandling() -> crate::Newtonsoft::Json::MetadataPropertyHandling;
            virtual(26) fn get_MissingMemberHandling() -> crate::Newtonsoft::Json::MissingMemberHandling;
            virtual(28) fn get_NullValueHandling() -> crate::Newtonsoft::Json::NullValueHandling;
            virtual(32) fn get_ObjectCreationHandling() -> crate::Newtonsoft::Json::ObjectCreationHandling;
            virtual(22) fn get_PreserveReferencesHandling() -> crate::Newtonsoft::Json::PreserveReferencesHandling;
            virtual(24) fn get_ReferenceLoopHandling() -> crate::Newtonsoft::Json::ReferenceLoopHandling;
            virtual(6) fn get_ReferenceResolver() -> __il::Gc<crate::Newtonsoft::Json::Serialization::IReferenceResolver>;
            virtual(10) fn get_SerializationBinder() -> __il::Gc<crate::Newtonsoft::Json::Serialization::ISerializationBinder>;
            virtual(55) fn get_StringEscapeHandling() -> crate::Newtonsoft::Json::StringEscapeHandling;
            virtual(12) fn get_TraceWriter() -> __il::Gc<crate::Newtonsoft::Json::Serialization::ITraceWriter>;
            virtual(18) fn get_TypeNameAssemblyFormat() -> crate::System::Runtime::Serialization::Formatters::FormatterAssemblyStyle;
            virtual(20) fn get_TypeNameAssemblyFormatHandling() -> crate::Newtonsoft::Json::TypeNameAssemblyFormatHandling;
            virtual(16) fn get_TypeNameHandling() -> crate::Newtonsoft::Json::TypeNameHandling;
            virtual(5) fn remove_Error(value: __il::Gc<crate::System::EventHandler_1<__il::Gc<crate::Newtonsoft::Json::Serialization::ErrorEventArgs>>>);
            virtual(9) fn set_Binder(value: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>);
            virtual(64) fn set_CheckAdditionalContent(value: bool);
            virtual(35) fn set_ConstructorHandling(value: crate::Newtonsoft::Json::ConstructorHandling);
            virtual(42) fn set_Context(value: crate::System::Runtime::Serialization::StreamingContext);
            virtual(40) fn set_ContractResolver(value: __il::Gc<crate::Newtonsoft::Json::Serialization::IContractResolver>);
            virtual(60) fn set_Culture(value: __il::Gc<crate::System::Globalization::CultureInfo>);
            virtual(46) fn set_DateFormatHandling(value: crate::Newtonsoft::Json::DateFormatHandling);
            virtual(58) fn set_DateFormatString(value: __il::Gc<__il::Il2CppString>);
            virtual(50) fn set_DateParseHandling(value: crate::Newtonsoft::Json::DateParseHandling);
            virtual(48) fn set_DateTimeZoneHandling(value: crate::Newtonsoft::Json::DateTimeZoneHandling);
            virtual(31) fn set_DefaultValueHandling(value: crate::Newtonsoft::Json::DefaultValueHandling);
            virtual(15) fn set_EqualityComparer(value: __il::Gc<crate::System::Collections::IEqualityComparer>);
            virtual(54) fn set_FloatFormatHandling(value: crate::Newtonsoft::Json::FloatFormatHandling);
            virtual(52) fn set_FloatParseHandling(value: crate::Newtonsoft::Json::FloatParseHandling);
            virtual(44) fn set_Formatting(value: crate::Newtonsoft::Json::Formatting);
            virtual(62) fn set_MaxDepth(value: crate::System::Nullable_1<i32>);
            virtual(37) fn set_MetadataPropertyHandling(value: crate::Newtonsoft::Json::MetadataPropertyHandling);
            virtual(27) fn set_MissingMemberHandling(value: crate::Newtonsoft::Json::MissingMemberHandling);
            virtual(29) fn set_NullValueHandling(value: crate::Newtonsoft::Json::NullValueHandling);
            virtual(33) fn set_ObjectCreationHandling(value: crate::Newtonsoft::Json::ObjectCreationHandling);
            virtual(23) fn set_PreserveReferencesHandling(value: crate::Newtonsoft::Json::PreserveReferencesHandling);
            virtual(25) fn set_ReferenceLoopHandling(value: crate::Newtonsoft::Json::ReferenceLoopHandling);
            virtual(7) fn set_ReferenceResolver(value: __il::Gc<crate::Newtonsoft::Json::Serialization::IReferenceResolver>);
            virtual(11) fn set_SerializationBinder(value: __il::Gc<crate::Newtonsoft::Json::Serialization::ISerializationBinder>);
            virtual(56) fn set_StringEscapeHandling(value: crate::Newtonsoft::Json::StringEscapeHandling);
            virtual(13) fn set_TraceWriter(value: __il::Gc<crate::Newtonsoft::Json::Serialization::ITraceWriter>);
            virtual(19) fn set_TypeNameAssemblyFormat(value: crate::System::Runtime::Serialization::Formatters::FormatterAssemblyStyle);
            virtual(21) fn set_TypeNameAssemblyFormatHandling(value: crate::Newtonsoft::Json::TypeNameAssemblyFormatHandling);
            virtual(17) fn set_TypeNameHandling(value: crate::Newtonsoft::Json::TypeNameHandling);
        }
    }
}
