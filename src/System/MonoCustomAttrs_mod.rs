use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+MonoCustomAttrs")]
cordl_type! {
    #[il2cpp("System", "MonoCustomAttrs", feature = "System+MonoCustomAttrs")]
    class MonoCustomAttrs: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+MonoCustomAttrs+AttributeInfo")]
            pub AttributeInfo = crate::System::MonoCustomAttrs_AttributeInfo;
        }
        methods {
            static fn GetBase(obj: __il::Gc<crate::System::Reflection::ICustomAttributeProvider>) -> __il::Gc<crate::System::Reflection::ICustomAttributeProvider>;
            static fn GetBaseEventDefinition(evt: __il::Gc<crate::System::Reflection::RuntimeEventInfo>) -> __il::Gc<crate::System::Reflection::EventInfo>;
            static fn GetBasePropertyDefinition(property: __il::Gc<crate::System::Reflection::RuntimePropertyInfo>) -> __il::Gc<crate::System::Reflection::PropertyInfo>;
            static fn GetCustomAttributesBase(obj: __il::Gc<crate::System::Reflection::ICustomAttributeProvider>, attributeType: __il::Gc<crate::System::Type>, inheritedOnly: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            static fn GetCustomAttributesDataBase(obj: __il::Gc<crate::System::Reflection::ICustomAttributeProvider>, attributeType: __il::Gc<crate::System::Type>, inheritedOnly: bool) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Reflection::CustomAttributeData>>>;
            static fn GetCustomAttributesDataInternal(obj: __il::Gc<crate::System::Reflection::ICustomAttributeProvider>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::CustomAttributeData>>>;
            static fn GetCustomAttributesData_Type__cordl_bool1(obj: __il::Gc<crate::System::Reflection::ICustomAttributeProvider>, attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Reflection::CustomAttributeData>>> = "GetCustomAttributesData";
            static fn GetCustomAttributesData__cordl_bool0(obj: __il::Gc<crate::System::Reflection::ICustomAttributeProvider>, inherit: bool) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Reflection::CustomAttributeData>>> = "GetCustomAttributesData";
            static fn GetCustomAttributesInternal(obj: __il::Gc<crate::System::Reflection::ICustomAttributeProvider>, attributeType: __il::Gc<crate::System::Type>, pseudoAttrs: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>;
            static fn GetCustomAttributes_Type__cordl_bool0(obj: __il::Gc<crate::System::Reflection::ICustomAttributeProvider>, attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            static fn GetCustomAttributes__cordl_bool1(obj: __il::Gc<crate::System::Reflection::ICustomAttributeProvider>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            static fn GetPseudoCustomAttributesData_ICustomAttributeProvider_Type0(obj: __il::Gc<crate::System::Reflection::ICustomAttributeProvider>, attributeType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::CustomAttributeData>>> = "GetPseudoCustomAttributesData";
            static fn GetPseudoCustomAttributesData_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::CustomAttributeData>>> = "GetPseudoCustomAttributesData";
            static fn GetPseudoCustomAttributes_ICustomAttributeProvider_Type0(obj: __il::Gc<crate::System::Reflection::ICustomAttributeProvider>, attributeType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetPseudoCustomAttributes";
            static fn GetPseudoCustomAttributes_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetPseudoCustomAttributes";
            static fn IsDefined(obj: __il::Gc<crate::System::Reflection::ICustomAttributeProvider>, attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            static fn IsDefinedInternal(obj: __il::Gc<crate::System::Reflection::ICustomAttributeProvider>, AttributeType: __il::Gc<crate::System::Type>) -> bool;
            static fn IsUserCattrProvider(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn RetrieveAttributeUsage(attributeType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::AttributeUsageAttribute>;
            static fn RetrieveAttributeUsageNoCache(attributeType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::AttributeUsageAttribute>;
        }
    }
}
#[cfg(feature = "cordl_class_System+MonoCustomAttrs+AttributeInfo")]
cordl_type! {
    #[il2cpp("System", "MonoCustomAttrs/AttributeInfo", feature = "System+MonoCustomAttrs+AttributeInfo")]
    class MonoCustomAttrs_AttributeInfo: __il::Il2CppObject {
        fields {
            pub _usage: __il::Gc<crate::System::AttributeUsageAttribute>,
            pub _inheritanceLevel: i32,
        }
        methods {
            ctor fn New(usage: __il::Gc<crate::System::AttributeUsageAttribute>, inheritanceLevel: i32);
            inst fn _ctor(usage: __il::Gc<crate::System::AttributeUsageAttribute>, inheritanceLevel: i32) = ".ctor";
            inst fn get_InheritanceLevel() -> i32;
            inst fn get_Usage() -> __il::Gc<crate::System::AttributeUsageAttribute>;
        }
    }
}
