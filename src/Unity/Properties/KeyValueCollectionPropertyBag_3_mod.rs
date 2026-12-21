use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+KeyValueCollectionPropertyBag_3")]
cordl_type! {
    #[il2cpp("Unity.Properties", "KeyValueCollectionPropertyBag`3", feature = "Unity+Properties+KeyValueCollectionPropertyBag_3")]
    class KeyValueCollectionPropertyBag_3<TDictionary, TKey, TValue>: crate::Unity::Properties::PropertyBag_1<TDictionary> {
        implements {
            crate::Unity::Properties::ICollectionPropertyBagAccept_1<TDictionary>,
            crate::Unity::Properties::ICollectionPropertyBag_2<TDictionary, crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::Unity::Properties::IDictionaryPropertyBagAccept_1<TDictionary>,
            crate::Unity::Properties::IDictionaryPropertyBag_3<TDictionary, TKey, TValue>,
            crate::Unity::Properties::IKeyedProperties_2<TDictionary, __il::Gc<__il::Il2CppObject>>,
            crate::Unity::Properties::IPropertyBag,
            crate::Unity::Properties::IPropertyBag_1<TDictionary>,
        }
        fields {
            pub m_KeyValuePairProperty: __il::Gc<crate::Unity::Properties::KeyValueCollectionPropertyBag_3_KeyValuePairProperty<TDictionary, TKey, TValue>>,
        }
        types {
            #[cfg(feature = "Unity+Properties+KeyValueCollectionPropertyBag_3+Enumerable")]
            pub Enumerable = crate::Unity::Properties::KeyValueCollectionPropertyBag_3_Enumerable<TDictionary, TKey, TValue>;
            #[cfg(feature = "Unity+Properties+KeyValueCollectionPropertyBag_3+KeyValuePairProperty")]
            pub KeyValuePairProperty = crate::Unity::Properties::KeyValueCollectionPropertyBag_3_KeyValuePairProperty<TDictionary, TKey, TValue>;
        }
        methods {
            virtual(12) fn GetProperties_0() -> crate::Unity::Properties::PropertyCollection_1<TDictionary> = "GetProperties";
            virtual(13) fn GetProperties_ByRefMut1(container: __il::ByRefMut<TDictionary>) -> crate::Unity::Properties::PropertyCollection_1<TDictionary> = "GetProperties";
            ctor fn New();
            inst fn Unity_Properties_ICollectionPropertyBagAccept_TDictionary__Accept(visitor: __il::Gc<crate::Unity::Properties::ICollectionPropertyBagVisitor>, container: __il::ByRefMut<TDictionary>) = "Unity.Properties.ICollectionPropertyBagAccept<TDictionary>.Accept";
            inst fn Unity_Properties_IDictionaryPropertyBagAccept_TDictionary__Accept(visitor: __il::Gc<crate::Unity::Properties::IDictionaryPropertyBagVisitor>, container: __il::ByRefMut<TDictionary>) = "Unity.Properties.IDictionaryPropertyBagAccept<TDictionary>.Accept";
            inst fn Unity_Properties_IKeyedProperties_TDictionary_System_Object__TryGetProperty(container: __il::ByRefMut<TDictionary>, key: __il::Gc<__il::Il2CppObject>, property: __il::ByRefMut<__il::Gc<crate::Unity::Properties::IProperty_1<TDictionary>>>) -> bool = "Unity.Properties.IKeyedProperties<TDictionary,System.Object>.TryGetProperty";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+KeyValueCollectionPropertyBag_3+Enumerable")]
cordl_type! {
    #[il2cpp("Unity.Properties", "KeyValueCollectionPropertyBag`3/Enumerable", feature = "Unity+Properties+KeyValueCollectionPropertyBag_3+Enumerable")]
    struct KeyValueCollectionPropertyBag_3_Enumerable<TDictionary, TKey, TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Unity::Properties::IProperty_1<TDictionary>>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_Dictionary: TDictionary,
            pub m_Property: __il::Gc<crate::Unity::Properties::KeyValueCollectionPropertyBag_3_KeyValuePairProperty<TDictionary, TKey, TValue>>,
        }
        types {
            #[cfg(feature = "Unity+Properties+KeyValueCollectionPropertyBag_3+Enumerable+Enumerator")]
            pub Enumerator = crate::Unity::Properties::KeyValueCollectionPropertyBag_3_Enumerable_Enumerator<TDictionary, TKey, TValue>;
        }
        methods {
            inst fn System_Collections_Generic_IEnumerable_Unity_Properties_IProperty_TDictionary___GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::Unity::Properties::IProperty_1<TDictionary>>>> = "System.Collections.Generic.IEnumerable<Unity.Properties.IProperty<TDictionary>>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(dictionary: TDictionary, property: __il::Gc<crate::Unity::Properties::KeyValueCollectionPropertyBag_3_KeyValuePairProperty<TDictionary, TKey, TValue>>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Properties+KeyValueCollectionPropertyBag_3+Enumerable+Enumerator"
)]
cordl_type! {
    #[il2cpp("Unity.Properties", "KeyValueCollectionPropertyBag`3/Enumerable/Enumerator", feature = "Unity+Properties+KeyValueCollectionPropertyBag_3+Enumerable+Enumerator")]
    class KeyValueCollectionPropertyBag_3_Enumerable_Enumerator<TDictionary, TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::Unity::Properties::IProperty_1<TDictionary>>>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Dictionary: TDictionary,
            pub m_Property: __il::Gc<crate::Unity::Properties::KeyValueCollectionPropertyBag_3_KeyValuePairProperty<TDictionary, TKey, TValue>>,
            pub m_Previous: TKey,
            pub m_Keys: __il::Gc<crate::System::Collections::Generic::List_1<TKey>>,
            pub m_Position: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            ctor fn New(dictionary: TDictionary, property: __il::Gc<crate::Unity::Properties::KeyValueCollectionPropertyBag_3_KeyValuePairProperty<TDictionary, TKey, TValue>>);
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(dictionary: TDictionary, property: __il::Gc<crate::Unity::Properties::KeyValueCollectionPropertyBag_3_KeyValuePairProperty<TDictionary, TKey, TValue>>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::Unity::Properties::IProperty_1<TDictionary>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Properties+KeyValueCollectionPropertyBag_3+KeyValuePairProperty"
)]
cordl_type! {
    #[il2cpp("Unity.Properties", "KeyValueCollectionPropertyBag`3/KeyValuePairProperty", feature = "Unity+Properties+KeyValueCollectionPropertyBag_3+KeyValuePairProperty")]
    class KeyValueCollectionPropertyBag_3_KeyValuePairProperty<TDictionary, TKey, TValue>: crate::Unity::Properties::Property_2<TDictionary, crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>> {
        implements {
            crate::Unity::Properties::IDictionaryElementProperty,
        }
        fields {
            pub _Key_k__BackingField: TKey,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<TDictionary>) -> crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<TDictionary>, value: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            inst fn get_Key() -> TKey;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ObjectKey() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_Key(value: TKey);
        }
    }
}
