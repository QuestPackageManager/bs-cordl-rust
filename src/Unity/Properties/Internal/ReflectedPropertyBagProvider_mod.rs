use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+ReflectedPropertyBagProvider")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "ReflectedPropertyBagProvider", feature = "Unity+Properties+Internal+ReflectedPropertyBagProvider")]
    class ReflectedPropertyBagProvider: __il::Il2CppObject {
        fields {
            pub m_CreatePropertyMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub m_CreatePropertyBagMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub m_CreateIndexedCollectionPropertyBagMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub m_CreateSetPropertyBagMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub m_CreateKeyValueCollectionPropertyBagMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub m_CreateKeyValuePairPropertyBagMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub m_CreateArrayPropertyBagMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub m_CreateListPropertyBagMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub m_CreateHashSetPropertyBagMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub m_CreateDictionaryPropertyBagMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
        }
        methods {
            inst fn CreateArrayPropertyBag<TElement>() -> __il::Gc<crate::Unity::Properties::IPropertyBag_1<__il::Gc<__il::Il2CppArray<TElement>>>>;
            inst fn CreateDictionaryPropertyBag<TKey, TValue>() -> __il::Gc<crate::Unity::Properties::IPropertyBag_1<__il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>>>;
            inst fn CreateHashSetPropertyBag<TElement>() -> __il::Gc<crate::Unity::Properties::IPropertyBag_1<__il::Gc<crate::System::Collections::Generic::HashSet_1<TElement>>>>;
            inst fn CreateIndexedCollectionPropertyBag<TList, TElement>() -> __il::Gc<crate::Unity::Properties::IPropertyBag_1<TList>>;
            inst fn CreateKeyValueCollectionPropertyBag<TDictionary, TKey, TValue>() -> __il::Gc<crate::Unity::Properties::IPropertyBag_1<TDictionary>>;
            inst fn CreateKeyValuePairPropertyBag<TKey, TValue>() -> __il::Gc<crate::Unity::Properties::IPropertyBag_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>;
            inst fn CreateListPropertyBag<TElement>() -> __il::Gc<crate::Unity::Properties::IPropertyBag_1<__il::Gc<crate::System::Collections::Generic::List_1<TElement>>>>;
            inst fn CreateProperty<TContainer, TValue>(member: __il::Gc<crate::Unity::Properties::IMemberInfo>, propertyBag: __il::Gc<crate::Unity::Properties::Internal::ReflectedPropertyBag_1<TContainer>>);
            inst fn CreatePropertyBag_1<TContainer>() -> __il::Gc<crate::Unity::Properties::IPropertyBag_1<TContainer>> = "CreatePropertyBag";
            inst fn CreatePropertyBag_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Unity::Properties::IPropertyBag> = "CreatePropertyBag";
            inst fn CreateSetPropertyBag<TSet, TValue>() -> __il::Gc<crate::Unity::Properties::IPropertyBag_1<TSet>>;
            static fn GetPropertyMembers(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Reflection::MemberInfo>>>;
            static fn IsValidMember(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> bool;
            static fn IsValidPropertyType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
