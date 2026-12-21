use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonProperty")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonProperty", feature = "Newtonsoft+Json+Serialization+JsonProperty")]
    class JsonProperty: __il::Il2CppObject {
        fields {
            pub _required: crate::System::Nullable_1<crate::Newtonsoft::Json::Required>,
            pub _hasExplicitDefaultValue: bool,
            pub _defaultValue: __il::Gc<__il::Il2CppObject>,
            pub _hasGeneratedDefaultValue: bool,
            pub _propertyName: __il::Gc<__il::Il2CppString>,
            pub _skipPropertyNameEscape: bool,
            pub _propertyType: __il::Gc<crate::System::Type>,
            pub _PropertyContract_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>,
            pub _DeclaringType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _Order_k__BackingField: crate::System::Nullable_1<i32>,
            pub _UnderlyingName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _ValueProvider_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::IValueProvider>,
            pub _AttributeProvider_k__BackingField: __il::Gc<crate::Newtonsoft::Json::Serialization::IAttributeProvider>,
            pub _Converter_k__BackingField: __il::Gc<crate::Newtonsoft::Json::JsonConverter>,
            pub _Ignored_k__BackingField: bool,
            pub _Readable_k__BackingField: bool,
            pub _Writable_k__BackingField: bool,
            pub _HasMemberAttribute_k__BackingField: bool,
            pub _IsReference_k__BackingField: crate::System::Nullable_1<bool>,
            pub _NullValueHandling_k__BackingField: crate::System::Nullable_1<crate::Newtonsoft::Json::NullValueHandling>,
            pub _DefaultValueHandling_k__BackingField: crate::System::Nullable_1<crate::Newtonsoft::Json::DefaultValueHandling>,
            pub _ReferenceLoopHandling_k__BackingField: crate::System::Nullable_1<crate::Newtonsoft::Json::ReferenceLoopHandling>,
            pub _ObjectCreationHandling_k__BackingField: crate::System::Nullable_1<crate::Newtonsoft::Json::ObjectCreationHandling>,
            pub _TypeNameHandling_k__BackingField: crate::System::Nullable_1<crate::Newtonsoft::Json::TypeNameHandling>,
            pub _ShouldSerialize_k__BackingField: __il::Gc<crate::System::Predicate_1<__il::Gc<__il::Il2CppObject>>>,
            pub _ShouldDeserialize_k__BackingField: __il::Gc<crate::System::Predicate_1<__il::Gc<__il::Il2CppObject>>>,
            pub _GetIsSpecified_k__BackingField: __il::Gc<crate::System::Predicate_1<__il::Gc<__il::Il2CppObject>>>,
            pub _SetIsSpecified_k__BackingField: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
            pub _ItemConverter_k__BackingField: __il::Gc<crate::Newtonsoft::Json::JsonConverter>,
            pub _ItemIsReference_k__BackingField: crate::System::Nullable_1<bool>,
            pub _ItemTypeNameHandling_k__BackingField: crate::System::Nullable_1<crate::Newtonsoft::Json::TypeNameHandling>,
            pub _ItemReferenceLoopHandling_k__BackingField: crate::System::Nullable_1<crate::Newtonsoft::Json::ReferenceLoopHandling>,
        }
        methods {
            inst fn GetResolvedDefaultValue() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn WritePropertyName(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>);
            inst fn _ctor() = ".ctor";
            inst fn get_AttributeProvider() -> __il::Gc<crate::Newtonsoft::Json::Serialization::IAttributeProvider>;
            inst fn get_Converter() -> __il::Gc<crate::Newtonsoft::Json::JsonConverter>;
            inst fn get_DeclaringType() -> __il::Gc<crate::System::Type>;
            inst fn get_DefaultValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_DefaultValueHandling() -> crate::System::Nullable_1<crate::Newtonsoft::Json::DefaultValueHandling>;
            inst fn get_GetIsSpecified() -> __il::Gc<crate::System::Predicate_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_HasMemberAttribute() -> bool;
            inst fn get_Ignored() -> bool;
            inst fn get_IsReference() -> crate::System::Nullable_1<bool>;
            inst fn get_IsRequiredSpecified() -> bool;
            inst fn get_ItemConverter() -> __il::Gc<crate::Newtonsoft::Json::JsonConverter>;
            inst fn get_ItemIsReference() -> crate::System::Nullable_1<bool>;
            inst fn get_ItemReferenceLoopHandling() -> crate::System::Nullable_1<crate::Newtonsoft::Json::ReferenceLoopHandling>;
            inst fn get_ItemTypeNameHandling() -> crate::System::Nullable_1<crate::Newtonsoft::Json::TypeNameHandling>;
            inst fn get_MemberConverter() -> __il::Gc<crate::Newtonsoft::Json::JsonConverter>;
            inst fn get_NullValueHandling() -> crate::System::Nullable_1<crate::Newtonsoft::Json::NullValueHandling>;
            inst fn get_ObjectCreationHandling() -> crate::System::Nullable_1<crate::Newtonsoft::Json::ObjectCreationHandling>;
            inst fn get_Order() -> crate::System::Nullable_1<i32>;
            inst fn get_PropertyContract() -> __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>;
            inst fn get_PropertyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PropertyType() -> __il::Gc<crate::System::Type>;
            inst fn get_Readable() -> bool;
            inst fn get_ReferenceLoopHandling() -> crate::System::Nullable_1<crate::Newtonsoft::Json::ReferenceLoopHandling>;
            inst fn get_Required() -> crate::Newtonsoft::Json::Required;
            inst fn get_SetIsSpecified() -> __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>;
            inst fn get_ShouldDeserialize() -> __il::Gc<crate::System::Predicate_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_ShouldSerialize() -> __il::Gc<crate::System::Predicate_1<__il::Gc<__il::Il2CppObject>>>;
            inst fn get_TypeNameHandling() -> crate::System::Nullable_1<crate::Newtonsoft::Json::TypeNameHandling>;
            inst fn get_UnderlyingName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ValueProvider() -> __il::Gc<crate::Newtonsoft::Json::Serialization::IValueProvider>;
            inst fn get_Writable() -> bool;
            inst fn set_AttributeProvider(value: __il::Gc<crate::Newtonsoft::Json::Serialization::IAttributeProvider>);
            inst fn set_Converter(value: __il::Gc<crate::Newtonsoft::Json::JsonConverter>);
            inst fn set_DeclaringType(value: __il::Gc<crate::System::Type>);
            inst fn set_DefaultValue(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_DefaultValueHandling(value: crate::System::Nullable_1<crate::Newtonsoft::Json::DefaultValueHandling>);
            inst fn set_GetIsSpecified(value: __il::Gc<crate::System::Predicate_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn set_HasMemberAttribute(value: bool);
            inst fn set_Ignored(value: bool);
            inst fn set_IsReference(value: crate::System::Nullable_1<bool>);
            inst fn set_ItemConverter(value: __il::Gc<crate::Newtonsoft::Json::JsonConverter>);
            inst fn set_ItemIsReference(value: crate::System::Nullable_1<bool>);
            inst fn set_ItemReferenceLoopHandling(value: crate::System::Nullable_1<crate::Newtonsoft::Json::ReferenceLoopHandling>);
            inst fn set_ItemTypeNameHandling(value: crate::System::Nullable_1<crate::Newtonsoft::Json::TypeNameHandling>);
            inst fn set_MemberConverter(value: __il::Gc<crate::Newtonsoft::Json::JsonConverter>);
            inst fn set_NullValueHandling(value: crate::System::Nullable_1<crate::Newtonsoft::Json::NullValueHandling>);
            inst fn set_ObjectCreationHandling(value: crate::System::Nullable_1<crate::Newtonsoft::Json::ObjectCreationHandling>);
            inst fn set_Order(value: crate::System::Nullable_1<i32>);
            inst fn set_PropertyContract(value: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonContract>);
            inst fn set_PropertyName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_PropertyType(value: __il::Gc<crate::System::Type>);
            inst fn set_Readable(value: bool);
            inst fn set_ReferenceLoopHandling(value: crate::System::Nullable_1<crate::Newtonsoft::Json::ReferenceLoopHandling>);
            inst fn set_Required(value: crate::Newtonsoft::Json::Required);
            inst fn set_SetIsSpecified(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>);
            inst fn set_ShouldDeserialize(value: __il::Gc<crate::System::Predicate_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn set_ShouldSerialize(value: __il::Gc<crate::System::Predicate_1<__il::Gc<__il::Il2CppObject>>>);
            inst fn set_TypeNameHandling(value: crate::System::Nullable_1<crate::Newtonsoft::Json::TypeNameHandling>);
            inst fn set_UnderlyingName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ValueProvider(value: __il::Gc<crate::Newtonsoft::Json::Serialization::IValueProvider>);
            inst fn set_Writable(value: bool);
        }
    }
}
