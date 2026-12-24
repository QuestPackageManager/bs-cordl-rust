use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonSerializerInternalBase")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonSerializerInternalBase", feature = "Newtonsoft+Json+Serialization+JsonSerializerInternalBase")]
    class JsonSerializerInternalBase: __il::Il2CppObject, contract = JsonSerializerInternalBase_Methods {
        fields {
            pub _currentErrorContext: __il::Gc<crate::Newtonsoft::Json::Serialization::ErrorContext>,
            pub _mappings: __il::Gc<crate::Newtonsoft::Json::Utilities::BidirectionalDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>,
            pub Serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>,
            pub TraceWriter: __il::Gc<crate::Newtonsoft::Json::Serialization::ITraceWriter>,
            pub InternalSerializer: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonSerializerProxy>,
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+Serialization+JsonSerializerInternalBase+ReferenceEqualsEqualityComparer")]
            pub ReferenceEqualsEqualityComparer = crate::Newtonsoft::Json::Serialization::JsonSerializerInternalBase_ReferenceEqualsEqualityComparer;
        }
        methods {
            inst fn ClearErrorContext();
            inst fn GetErrorContext(currentObject: __il::Gc<__il::Il2CppObject>, member: __il::Gc<__il::Il2CppObject>, path: __il::Gc<__il::Il2CppString>, error: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::ErrorContext>;
            inst fn IsErrorHandled(currentObject: __il::Gc<__il::Il2CppObject>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>, keyValue: __il::Gc<__il::Il2CppObject>, lineInfo: __il::Gc<crate::Newtonsoft::Json::IJsonLineInfo>, path: __il::Gc<__il::Il2CppString>, ex: __il::Gc<crate::System::Exception>) -> bool;
            ctor fn New(serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn ResolvedNullValueHandling(containerContract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonObjectContract>, property: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>) -> crate::Newtonsoft::Json::NullValueHandling;
            inst fn _ctor(serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) = ".ctor";
            inst fn get_DefaultReferenceMappings() -> __il::Gc<crate::Newtonsoft::Json::Utilities::BidirectionalDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_Newtonsoft+Json+Serialization+JsonSerializerInternalBase+ReferenceEqualsEqualityComparer"
)]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonSerializerInternalBase/ReferenceEqualsEqualityComparer", feature = "Newtonsoft+Json+Serialization+JsonSerializerInternalBase+ReferenceEqualsEqualityComparer")]
    class JsonSerializerInternalBase_ReferenceEqualsEqualityComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<__il::Gc<__il::Il2CppObject>>,
        }
        methods {
            ctor fn New();
            inst fn System_Collections_Generic_IEqualityComparer_System_Object__Equals(x: __il::Gc<__il::Il2CppObject>, y: __il::Gc<__il::Il2CppObject>) -> bool = "System.Collections.Generic.IEqualityComparer<System.Object>.Equals";
            inst fn System_Collections_Generic_IEqualityComparer_System_Object__GetHashCode(obj: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.Generic.IEqualityComparer<System.Object>.GetHashCode";
            inst fn _ctor() = ".ctor";
        }
    }
}
