use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonSerializer")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonSerializer", feature = "Newtonsoft+Json+JsonSerializer")]
    class JsonSerializer: __il::Il2CppObject {
        fields {
            pub _typeNameHandling: crate::Newtonsoft::Json::TypeNameHandling,
            pub _typeNameAssemblyFormatHandling: crate::Newtonsoft::Json::TypeNameAssemblyFormatHandling,
            pub _preserveReferencesHandling: crate::Newtonsoft::Json::PreserveReferencesHandling,
            pub _referenceLoopHandling: crate::Newtonsoft::Json::ReferenceLoopHandling,
            pub _missingMemberHandling: crate::Newtonsoft::Json::MissingMemberHandling,
            pub _objectCreationHandling: crate::Newtonsoft::Json::ObjectCreationHandling,
            pub _nullValueHandling: crate::Newtonsoft::Json::NullValueHandling,
            pub _defaultValueHandling: crate::Newtonsoft::Json::DefaultValueHandling,
            pub _constructorHandling: crate::Newtonsoft::Json::ConstructorHandling,
            pub _metadataPropertyHandling: crate::Newtonsoft::Json::MetadataPropertyHandling,
            pub _converters: __il::Gc<crate::Newtonsoft::Json::JsonConverterCollection>,
            pub _contractResolver: __il::Gc<crate::Newtonsoft::Json::Serialization::IContractResolver>,
            pub _traceWriter: __il::Gc<crate::Newtonsoft::Json::Serialization::ITraceWriter>,
            pub _equalityComparer: __il::Gc<crate::System::Collections::IEqualityComparer>,
            pub _serializationBinder: __il::Gc<crate::Newtonsoft::Json::Serialization::ISerializationBinder>,
            pub _context: crate::System::Runtime::Serialization::StreamingContext,
            pub _referenceResolver: __il::Gc<crate::Newtonsoft::Json::Serialization::IReferenceResolver>,
            pub _formatting: crate::System::Nullable_1<crate::Newtonsoft::Json::Formatting>,
            pub _dateFormatHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::DateFormatHandling>,
            pub _dateTimeZoneHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::DateTimeZoneHandling>,
            pub _dateParseHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::DateParseHandling>,
            pub _floatFormatHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::FloatFormatHandling>,
            pub _floatParseHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::FloatParseHandling>,
            pub _stringEscapeHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::StringEscapeHandling>,
            pub _culture: __il::Gc<crate::System::Globalization::CultureInfo>,
            pub _maxDepth: crate::System::Nullable_1<i32>,
            pub _maxDepthSet: bool,
            pub _checkAdditionalContent: crate::System::Nullable_1<bool>,
            pub _dateFormatString: __il::Gc<__il::Il2CppString>,
            pub _dateFormatStringSet: bool,
            pub Error: __il::Gc<crate::System::EventHandler_1<__il::Gc<crate::Newtonsoft::Json::Serialization::ErrorEventArgs>>>,
        }
        methods {
            static fn ApplySerializerSettings(serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>, settings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>);
            static fn CreateDefault_0() -> __il::Gc<crate::Newtonsoft::Json::JsonSerializer> = "CreateDefault";
            static fn CreateDefault_JsonSerializerSettings1(settings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>) -> __il::Gc<crate::Newtonsoft::Json::JsonSerializer> = "CreateDefault";
            inst fn CreateTraceJsonReader(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::TraceJsonReader>;
            static fn Create_0() -> __il::Gc<crate::Newtonsoft::Json::JsonSerializer> = "Create";
            static fn Create_JsonSerializerSettings1(settings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>) -> __il::Gc<crate::Newtonsoft::Json::JsonSerializer> = "Create";
            virtual(66) fn DeserializeInternal(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            inst fn Deserialize_JsonReader0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<__il::Il2CppObject> = "Deserialize";
            inst fn Deserialize_JsonReader2<T>(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> T = "Deserialize";
            inst fn Deserialize_JsonReader_Type3(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "Deserialize";
            inst fn Deserialize_TextReader_Type1(reader: __il::Gc<crate::System::IO::TextReader>, objectType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "Deserialize";
            static fn GetMatchingConverter_IList_1_Type1(converters: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>, objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::JsonConverter> = "GetMatchingConverter";
            inst fn GetMatchingConverter_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::JsonConverter> = "GetMatchingConverter";
            inst fn GetReferenceResolver() -> __il::Gc<crate::Newtonsoft::Json::Serialization::IReferenceResolver>;
            inst fn IsCheckAdditionalContentSet() -> bool;
            ctor fn New();
            inst fn OnError(e: __il::Gc<crate::Newtonsoft::Json::Serialization::ErrorEventArgs>);
            virtual(65) fn PopulateInternal(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, target: __il::Gc<__il::Il2CppObject>);
            inst fn Populate_JsonReader1(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, target: __il::Gc<__il::Il2CppObject>) = "Populate";
            inst fn Populate_TextReader0(reader: __il::Gc<crate::System::IO::TextReader>, target: __il::Gc<__il::Il2CppObject>) = "Populate";
            inst fn ResetReader(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, previousCulture: __il::Gc<crate::System::Globalization::CultureInfo>, previousDateTimeZoneHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::DateTimeZoneHandling>, previousDateParseHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::DateParseHandling>, previousFloatParseHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::FloatParseHandling>, previousMaxDepth: crate::System::Nullable_1<i32>, previousDateFormatString: __il::Gc<__il::Il2CppString>);
            virtual(67) fn SerializeInternal(jsonWriter: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, objectType: __il::Gc<crate::System::Type>);
            inst fn Serialize_JsonWriter3(jsonWriter: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>) = "Serialize";
            inst fn Serialize_JsonWriter_Type1(jsonWriter: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, objectType: __il::Gc<crate::System::Type>) = "Serialize";
            inst fn Serialize_TextWriter0(textWriter: __il::Gc<crate::System::IO::TextWriter>, value: __il::Gc<__il::Il2CppObject>) = "Serialize";
            inst fn Serialize_TextWriter_Type2(textWriter: __il::Gc<crate::System::IO::TextWriter>, value: __il::Gc<__il::Il2CppObject>, objectType: __il::Gc<crate::System::Type>) = "Serialize";
            inst fn SetupReader(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, previousCulture: __il::ByRefMut<__il::Gc<crate::System::Globalization::CultureInfo>>, previousDateTimeZoneHandling: __il::ByRefMut<crate::System::Nullable_1<crate::Newtonsoft::Json::DateTimeZoneHandling>>, previousDateParseHandling: __il::ByRefMut<crate::System::Nullable_1<crate::Newtonsoft::Json::DateParseHandling>>, previousFloatParseHandling: __il::ByRefMut<crate::System::Nullable_1<crate::Newtonsoft::Json::FloatParseHandling>>, previousMaxDepth: __il::ByRefMut<crate::System::Nullable_1<i32>>, previousDateFormatString: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            inst fn _ctor() = ".ctor";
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
