use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+ReflectionUtils")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "ReflectionUtils", feature = "Newtonsoft+Json+Utilities+ReflectionUtils")]
    class ReflectionUtils: __il::Il2CppObject {
        methods {
            static fn CanReadMemberValue(member: __il::Gc<crate::System::Reflection::MemberInfo>, nonPublic: bool) -> bool;
            static fn CanSetMemberValue(member: __il::Gc<crate::System::Reflection::MemberInfo>, nonPublic: bool, canSetReadOnly: bool) -> bool;
            static fn EnsureNotByRefType(t: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn EnsureNotNullableType(t: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn GetAssemblyDelimiterIndex(fullyQualifiedTypeName: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<i32>;
            static fn GetAttribute_Il2CppObject0<T>(attributeProvider: __il::Gc<__il::Il2CppObject>) -> T = "GetAttribute";
            static fn GetAttribute__cordl_bool1<T>(attributeProvider: __il::Gc<__il::Il2CppObject>, inherit: bool) -> T = "GetAttribute";
            static fn GetAttributes_Type__cordl_bool1(attributeProvider: __il::Gc<__il::Il2CppObject>, attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>> = "GetAttributes";
            static fn GetAttributes__cordl_bool0<T>(attributeProvider: __il::Gc<__il::Il2CppObject>, inherit: bool) -> __il::Gc<__il::Il2CppArray<T>> = "GetAttributes";
            static fn GetBaseDefinition(propertyInfo: __il::Gc<crate::System::Reflection::PropertyInfo>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            static fn GetChildPrivateFields(initialFields: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Reflection::MemberInfo>>>, _cordl_type: __il::Gc<crate::System::Type>, bindingAttr: crate::System::Reflection::BindingFlags);
            static fn GetChildPrivateProperties(initialProperties: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Reflection::PropertyInfo>>>, _cordl_type: __il::Gc<crate::System::Type>, bindingAttr: crate::System::Reflection::BindingFlags);
            static fn GetCollectionItemType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn GetDefaultConstructor_Type0(t: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::ConstructorInfo> = "GetDefaultConstructor";
            static fn GetDefaultConstructor__cordl_bool1(t: __il::Gc<crate::System::Type>, nonPublic: bool) -> __il::Gc<crate::System::Reflection::ConstructorInfo> = "GetDefaultConstructor";
            static fn GetDefaultValue(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetDictionaryKeyValueTypes(dictionaryType: __il::Gc<crate::System::Type>, keyType: __il::ByRefMut<__il::Gc<crate::System::Type>>, valueType: __il::ByRefMut<__il::Gc<crate::System::Type>>);
            static fn GetFields(targetType: __il::Gc<crate::System::Type>, bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Reflection::FieldInfo>>>;
            static fn GetFieldsAndProperties(_cordl_type: __il::Gc<crate::System::Type>, bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Reflection::MemberInfo>>>;
            static fn GetFullyQualifiedTypeName(t: __il::Gc<crate::System::Type>, binder: __il::Gc<crate::Newtonsoft::Json::Serialization::ISerializationBinder>) -> __il::Gc<__il::Il2CppString>;
            static fn GetMemberInfoFromType(targetType: __il::Gc<crate::System::Type>, memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Reflection::MemberInfo>;
            static fn GetMemberUnderlyingType(member: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Type>;
            static fn GetMemberValue(member: __il::Gc<crate::System::Reflection::MemberInfo>, target: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetObjectType(v: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Type>;
            static fn GetProperties(targetType: __il::Gc<crate::System::Type>, bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Reflection::PropertyInfo>>>;
            static fn GetTypeName(t: __il::Gc<crate::System::Type>, assemblyFormat: crate::Newtonsoft::Json::TypeNameAssemblyFormatHandling, binder: __il::Gc<crate::Newtonsoft::Json::Serialization::ISerializationBinder>) -> __il::Gc<__il::Il2CppString>;
            static fn HasDefaultConstructor(t: __il::Gc<crate::System::Type>, nonPublic: bool) -> bool;
            static fn ImplementsGenericDefinition_ByRefMut1(_cordl_type: __il::Gc<crate::System::Type>, genericInterfaceDefinition: __il::Gc<crate::System::Type>, implementingType: __il::ByRefMut<__il::Gc<crate::System::Type>>) -> bool = "ImplementsGenericDefinition";
            static fn ImplementsGenericDefinition_Type_Type0(_cordl_type: __il::Gc<crate::System::Type>, genericInterfaceDefinition: __il::Gc<crate::System::Type>) -> bool = "ImplementsGenericDefinition";
            static fn InheritsGenericDefinitionInternal(_cordl_type: __il::Gc<crate::System::Type>, genericClassDefinition: __il::Gc<crate::System::Type>, implementingType: __il::ByRefMut<__il::Gc<crate::System::Type>>) -> bool;
            static fn InheritsGenericDefinition_ByRefMut1(_cordl_type: __il::Gc<crate::System::Type>, genericClassDefinition: __il::Gc<crate::System::Type>, implementingType: __il::ByRefMut<__il::Gc<crate::System::Type>>) -> bool = "InheritsGenericDefinition";
            static fn InheritsGenericDefinition_Type_Type0(_cordl_type: __il::Gc<crate::System::Type>, genericClassDefinition: __il::Gc<crate::System::Type>) -> bool = "InheritsGenericDefinition";
            static fn IsByRefLikeType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsGenericDefinition(_cordl_type: __il::Gc<crate::System::Type>, genericInterfaceDefinition: __il::Gc<crate::System::Type>) -> bool;
            static fn IsIndexedProperty(property: __il::Gc<crate::System::Reflection::PropertyInfo>) -> bool;
            static fn IsMethodOverridden(currentType: __il::Gc<crate::System::Type>, methodDeclaringType: __il::Gc<crate::System::Type>, method: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsNullable(t: __il::Gc<crate::System::Type>) -> bool;
            static fn IsNullableType(t: __il::Gc<crate::System::Type>) -> bool;
            static fn IsOverridenGenericMember(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, bindingAttr: crate::System::Reflection::BindingFlags) -> bool;
            static fn IsPublic(property: __il::Gc<crate::System::Reflection::PropertyInfo>) -> bool;
            static fn IsVirtual(propertyInfo: __il::Gc<crate::System::Reflection::PropertyInfo>) -> bool;
            static fn RemoveAssemblyDetails(fullyQualifiedTypeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn RemoveFlag(bindingAttr: crate::System::Reflection::BindingFlags, flag: crate::System::Reflection::BindingFlags) -> crate::System::Reflection::BindingFlags;
            static fn SetMemberValue(member: __il::Gc<crate::System::Reflection::MemberInfo>, target: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            static fn SplitFullyQualifiedTypeName(fullyQualifiedTypeName: __il::Gc<__il::Il2CppString>) -> crate::Newtonsoft::Json::Utilities::StructMultiKey_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>;
        }
    }
}
