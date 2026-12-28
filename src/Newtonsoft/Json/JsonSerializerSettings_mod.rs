use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonSerializerSettings")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonSerializerSettings", feature = "Newtonsoft+Json+JsonSerializerSettings")]
    class JsonSerializerSettings: __il::Il2CppObject {
        fields {
            pub _formatting: crate::System::Nullable_1<crate::Newtonsoft::Json::Formatting>,
            pub _dateFormatHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::DateFormatHandling>,
            pub _dateTimeZoneHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::DateTimeZoneHandling>,
            pub _dateParseHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::DateParseHandling>,
            pub _floatFormatHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::FloatFormatHandling>,
            pub _floatParseHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::FloatParseHandling>,
            pub _stringEscapeHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::StringEscapeHandling>,
            pub _culture: __il::Gc<crate::System::Globalization::CultureInfo>,
            pub _checkAdditionalContent: crate::System::Nullable_1<bool>,
            pub _maxDepth: crate::System::Nullable_1<i32>,
            pub _maxDepthSet: bool,
            pub _dateFormatString: __il::Gc<__il::Il2CppString>,
            pub _dateFormatStringSet: bool,
            pub _typeNameAssemblyFormatHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::TypeNameAssemblyFormatHandling>,
            pub _defaultValueHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::DefaultValueHandling>,
            pub _preserveReferencesHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::PreserveReferencesHandling>,
            pub _nullValueHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::NullValueHandling>,
            pub _objectCreationHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::ObjectCreationHandling>,
            pub _missingMemberHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::MissingMemberHandling>,
            pub _referenceLoopHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::ReferenceLoopHandling>,
            pub _context: crate::System::Nullable_1<crate::System::Runtime::Serialization::StreamingContext>,
            pub _constructorHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::ConstructorHandling>,
            pub _typeNameHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::TypeNameHandling>,
            pub _metadataPropertyHandling: crate::System::Nullable_1<crate::Newtonsoft::Json::MetadataPropertyHandling>,
            pub _Converters_k__BackingField: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>,
            pub _ContractResolver_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::IContractResolver>,
            pub _EqualityComparer_k__BackingField: __il::Gc<crate::System::Collections::IEqualityComparer>,
            pub _ReferenceResolverProvider_k__BackingField: __il::Gc<crate::System::Func_1<__il::Gc<crate::Newtonsoft::Json::Serialization::IReferenceResolver>>>,
            pub _TraceWriter_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::ITraceWriter>,
            pub _SerializationBinder_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::ISerializationBinder>,
            pub _Error_k__BackingField: __il::Gc<crate::System::EventHandler_1<__il::Gc<crate::Newtonsoft::Json::Serialization::ErrorEventArgs>>>,
        }
        consts {
            DefaultCheckAdditionalContent: bool = false;
            DefaultConstructorHandling: crate::Newtonsoft::Json::ConstructorHandling = <crate::Newtonsoft::Json::ConstructorHandling>::Default;
            DefaultDateFormatHandling: crate::Newtonsoft::Json::DateFormatHandling = <crate::Newtonsoft::Json::DateFormatHandling>::IsoDateFormat;
            DefaultDateFormatString: &'static str = "yyyy'-'MM'-'dd'T'HH':'mm':'ss.FFFFFFFK";
            DefaultDateParseHandling: crate::Newtonsoft::Json::DateParseHandling = <crate::Newtonsoft::Json::DateParseHandling>::DateTime;
            DefaultDateTimeZoneHandling: crate::Newtonsoft::Json::DateTimeZoneHandling = <crate::Newtonsoft::Json::DateTimeZoneHandling>::RoundtripKind;
            DefaultDefaultValueHandling: crate::Newtonsoft::Json::DefaultValueHandling = <crate::Newtonsoft::Json::DefaultValueHandling>::Include;
            DefaultFloatFormatHandling: crate::Newtonsoft::Json::FloatFormatHandling = <crate::Newtonsoft::Json::FloatFormatHandling>::String;
            DefaultFloatParseHandling: crate::Newtonsoft::Json::FloatParseHandling = <crate::Newtonsoft::Json::FloatParseHandling>::Double;
            DefaultFormatting: crate::Newtonsoft::Json::Formatting = <crate::Newtonsoft::Json::Formatting>::None;
            DefaultMaxDepth: i32 = 64i32;
            DefaultMetadataPropertyHandling: crate::Newtonsoft::Json::MetadataPropertyHandling = <crate::Newtonsoft::Json::MetadataPropertyHandling>::Default;
            DefaultMissingMemberHandling: crate::Newtonsoft::Json::MissingMemberHandling = <crate::Newtonsoft::Json::MissingMemberHandling>::Ignore;
            DefaultNullValueHandling: crate::Newtonsoft::Json::NullValueHandling = <crate::Newtonsoft::Json::NullValueHandling>::Include;
            DefaultObjectCreationHandling: crate::Newtonsoft::Json::ObjectCreationHandling = <crate::Newtonsoft::Json::ObjectCreationHandling>::Auto;
            DefaultPreserveReferencesHandling: crate::Newtonsoft::Json::PreserveReferencesHandling = <crate::Newtonsoft::Json::PreserveReferencesHandling>::None;
            DefaultReferenceLoopHandling: crate::Newtonsoft::Json::ReferenceLoopHandling = <crate::Newtonsoft::Json::ReferenceLoopHandling>::Error;
            DefaultStringEscapeHandling: crate::Newtonsoft::Json::StringEscapeHandling = <crate::Newtonsoft::Json::StringEscapeHandling>::Default;
            DefaultTypeNameAssemblyFormatHandling: crate::Newtonsoft::Json::TypeNameAssemblyFormatHandling = <crate::Newtonsoft::Json::TypeNameAssemblyFormatHandling>::Simple;
            DefaultTypeNameHandling: crate::Newtonsoft::Json::TypeNameHandling = <crate::Newtonsoft::Json::TypeNameHandling>::None;
        }
        methods {
            ctor fn New_0();
            ctor fn New_JsonSerializerSettings1(original: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_JsonSerializerSettings1(original: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>) = ".ctor";
            inst fn get_Binder() -> __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>;
            inst fn get_CheckAdditionalContent() -> bool;
            inst fn get_ConstructorHandling() -> crate::Newtonsoft::Json::ConstructorHandling;
            inst fn get_Context() -> crate::System::Runtime::Serialization::StreamingContext;
            inst fn get_ContractResolver() -> __il::Gc<crate::Newtonsoft::Json::Serialization::IContractResolver>;
            inst fn get_Converters() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>;
            inst fn get_Culture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn get_DateFormatHandling() -> crate::Newtonsoft::Json::DateFormatHandling;
            inst fn get_DateFormatString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DateParseHandling() -> crate::Newtonsoft::Json::DateParseHandling;
            inst fn get_DateTimeZoneHandling() -> crate::Newtonsoft::Json::DateTimeZoneHandling;
            inst fn get_DefaultValueHandling() -> crate::Newtonsoft::Json::DefaultValueHandling;
            inst fn get_EqualityComparer() -> __il::Gc<crate::System::Collections::IEqualityComparer>;
            inst fn get_Error() -> __il::Gc<crate::System::EventHandler_1<__il::Gc<crate::Newtonsoft::Json::Serialization::ErrorEventArgs>>>;
            inst fn get_FloatFormatHandling() -> crate::Newtonsoft::Json::FloatFormatHandling;
            inst fn get_FloatParseHandling() -> crate::Newtonsoft::Json::FloatParseHandling;
            inst fn get_Formatting() -> crate::Newtonsoft::Json::Formatting;
            inst fn get_MaxDepth() -> crate::System::Nullable_1<i32>;
            inst fn get_MetadataPropertyHandling() -> crate::Newtonsoft::Json::MetadataPropertyHandling;
            inst fn get_MissingMemberHandling() -> crate::Newtonsoft::Json::MissingMemberHandling;
            inst fn get_NullValueHandling() -> crate::Newtonsoft::Json::NullValueHandling;
            inst fn get_ObjectCreationHandling() -> crate::Newtonsoft::Json::ObjectCreationHandling;
            inst fn get_PreserveReferencesHandling() -> crate::Newtonsoft::Json::PreserveReferencesHandling;
            inst fn get_ReferenceLoopHandling() -> crate::Newtonsoft::Json::ReferenceLoopHandling;
            inst fn get_ReferenceResolver() -> __il::Gc<crate::Newtonsoft::Json::Serialization::IReferenceResolver>;
            inst fn get_ReferenceResolverProvider() -> __il::Gc<crate::System::Func_1<__il::Gc<crate::Newtonsoft::Json::Serialization::IReferenceResolver>>>;
            inst fn get_SerializationBinder() -> __il::Gc<crate::Newtonsoft::Json::Serialization::ISerializationBinder>;
            inst fn get_StringEscapeHandling() -> crate::Newtonsoft::Json::StringEscapeHandling;
            inst fn get_TraceWriter() -> __il::Gc<crate::Newtonsoft::Json::Serialization::ITraceWriter>;
            inst fn get_TypeNameAssemblyFormat() -> crate::System::Runtime::Serialization::Formatters::FormatterAssemblyStyle;
            inst fn get_TypeNameAssemblyFormatHandling() -> crate::Newtonsoft::Json::TypeNameAssemblyFormatHandling;
            inst fn get_TypeNameHandling() -> crate::Newtonsoft::Json::TypeNameHandling;
            inst fn set_Binder(value: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>);
            inst fn set_CheckAdditionalContent(value: bool);
            inst fn set_ConstructorHandling(value: crate::Newtonsoft::Json::ConstructorHandling);
            inst fn set_Context(value: crate::System::Runtime::Serialization::StreamingContext);
            inst fn set_ContractResolver(value: __il::Gc<crate::Newtonsoft::Json::Serialization::IContractResolver>);
            inst fn set_Converters(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>);
            inst fn set_Culture(value: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn set_DateFormatHandling(value: crate::Newtonsoft::Json::DateFormatHandling);
            inst fn set_DateFormatString(value: __il::Gc<__il::Il2CppString>);
            inst fn set_DateParseHandling(value: crate::Newtonsoft::Json::DateParseHandling);
            inst fn set_DateTimeZoneHandling(value: crate::Newtonsoft::Json::DateTimeZoneHandling);
            inst fn set_DefaultValueHandling(value: crate::Newtonsoft::Json::DefaultValueHandling);
            inst fn set_EqualityComparer(value: __il::Gc<crate::System::Collections::IEqualityComparer>);
            inst fn set_Error(value: __il::Gc<crate::System::EventHandler_1<__il::Gc<crate::Newtonsoft::Json::Serialization::ErrorEventArgs>>>);
            inst fn set_FloatFormatHandling(value: crate::Newtonsoft::Json::FloatFormatHandling);
            inst fn set_FloatParseHandling(value: crate::Newtonsoft::Json::FloatParseHandling);
            inst fn set_Formatting(value: crate::Newtonsoft::Json::Formatting);
            inst fn set_MaxDepth(value: crate::System::Nullable_1<i32>);
            inst fn set_MetadataPropertyHandling(value: crate::Newtonsoft::Json::MetadataPropertyHandling);
            inst fn set_MissingMemberHandling(value: crate::Newtonsoft::Json::MissingMemberHandling);
            inst fn set_NullValueHandling(value: crate::Newtonsoft::Json::NullValueHandling);
            inst fn set_ObjectCreationHandling(value: crate::Newtonsoft::Json::ObjectCreationHandling);
            inst fn set_PreserveReferencesHandling(value: crate::Newtonsoft::Json::PreserveReferencesHandling);
            inst fn set_ReferenceLoopHandling(value: crate::Newtonsoft::Json::ReferenceLoopHandling);
            inst fn set_ReferenceResolver(value: __il::Gc<crate::Newtonsoft::Json::Serialization::IReferenceResolver>);
            inst fn set_ReferenceResolverProvider(value: __il::Gc<crate::System::Func_1<__il::Gc<crate::Newtonsoft::Json::Serialization::IReferenceResolver>>>);
            inst fn set_SerializationBinder(value: __il::Gc<crate::Newtonsoft::Json::Serialization::ISerializationBinder>);
            inst fn set_StringEscapeHandling(value: crate::Newtonsoft::Json::StringEscapeHandling);
            inst fn set_TraceWriter(value: __il::Gc<crate::Newtonsoft::Json::Serialization::ITraceWriter>);
            inst fn set_TypeNameAssemblyFormat(value: crate::System::Runtime::Serialization::Formatters::FormatterAssemblyStyle);
            inst fn set_TypeNameAssemblyFormatHandling(value: crate::Newtonsoft::Json::TypeNameAssemblyFormatHandling);
            inst fn set_TypeNameHandling(value: crate::Newtonsoft::Json::TypeNameHandling);
        }
    }
}
