use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonContract")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonContract", feature = "Newtonsoft+Json+Serialization+JsonContract")]
    class JsonContract: __il::Il2CppObject, contract = JsonContract_Methods {
        fields {
            pub IsNullable: bool,
            pub IsConvertable: bool,
            pub IsEnum: bool,
            pub NonNullableUnderlyingType: __il::Gc<crate::System::Type>,
            pub InternalReadType: crate::Newtonsoft::Json::ReadType,
            pub ContractType: crate::Newtonsoft::Json::Serialization::JsonContractType,
            pub IsReadOnlyOrFixedSize: bool,
            pub IsSealed: bool,
            pub IsInstantiable: bool,
            pub _onDeserializedCallbacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Serialization::SerializationCallback>>>,
            pub _onDeserializingCallbacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Serialization::SerializationCallback>>>,
            pub _onSerializedCallbacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Serialization::SerializationCallback>>>,
            pub _onSerializingCallbacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Serialization::SerializationCallback>>>,
            pub _onErrorCallbacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Serialization::SerializationErrorCallback>>>,
            pub _createdType: __il::Gc<crate::System::Type>,
            pub _UnderlyingType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _IsReference_k__BackingField: crate::System::Nullable_1<bool>,
            pub _Converter_k__BackingField: __il::Gc<crate::Newtonsoft::Json::JsonConverter>,
            pub _InternalConverter_k__BackingField: __il::Gc<crate::Newtonsoft::Json::JsonConverter>,
            pub _DefaultCreator_k__BackingField: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppObject>>>,
            pub _DefaultCreatorNonPublic_k__BackingField: bool,
        }
        methods {
            static fn CreateSerializationCallback(callbackMethodInfo: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::SerializationCallback>;
            static fn CreateSerializationErrorCallback(callbackMethodInfo: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::SerializationErrorCallback>;
            inst fn InvokeOnDeserialized(o: __il::Gc<__il::Il2CppObject>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn InvokeOnDeserializing(o: __il::Gc<__il::Il2CppObject>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn InvokeOnError(o: __il::Gc<__il::Il2CppObject>, context: crate::System::Runtime::Serialization::StreamingContext, errorContext: __il::Gc<crate::Newtonsoft::Json::Serialization::ErrorContext>);
            inst fn InvokeOnSerialized(o: __il::Gc<__il::Il2CppObject>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn InvokeOnSerializing(o: __il::Gc<__il::Il2CppObject>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New(underlyingType: __il::Gc<crate::System::Type>);
            inst fn _ctor(underlyingType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_Converter() -> __il::Gc<crate::Newtonsoft::Json::JsonConverter>;
            inst fn get_CreatedType() -> __il::Gc<crate::System::Type>;
            inst fn get_DefaultCreator() -> __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_DefaultCreatorNonPublic() -> bool;
            inst fn get_InternalConverter() -> __il::Gc<crate::Newtonsoft::Json::JsonConverter>;
            inst fn get_IsReference() -> crate::System::Nullable_1<bool>;
            inst fn get_OnDeserializedCallbacks() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Serialization::SerializationCallback>>>;
            inst fn get_OnDeserializingCallbacks() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Serialization::SerializationCallback>>>;
            inst fn get_OnErrorCallbacks() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Serialization::SerializationErrorCallback>>>;
            inst fn get_OnSerializedCallbacks() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Serialization::SerializationCallback>>>;
            inst fn get_OnSerializingCallbacks() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Newtonsoft::Json::Serialization::SerializationCallback>>>;
            inst fn get_UnderlyingType() -> __il::Gc<crate::System::Type>;
            inst fn set_Converter(value: __il::Gc<crate::Newtonsoft::Json::JsonConverter>);
            inst fn set_CreatedType(value: __il::Gc<crate::System::Type>);
            inst fn set_DefaultCreator(value: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn set_DefaultCreatorNonPublic(value: bool);
            inst fn set_InternalConverter(value: __il::Gc<crate::Newtonsoft::Json::JsonConverter>);
            inst fn set_IsReference(value: crate::System::Nullable_1<bool>);
        }
    }
}
