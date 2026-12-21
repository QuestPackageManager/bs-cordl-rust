use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+PropertyCollection_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "PropertyCollection`1", feature = "Unity+Properties+PropertyCollection_1")]
    struct PropertyCollection_1<TContainer> {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_Type: crate::Unity::Properties::PropertyCollection_1_EnumeratorType<TContainer>,
            pub m_Enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>>,
            pub m_Properties: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>>,
            pub m_IndexedCollectionPropertyBag: crate::Unity::Properties::IndexedCollectionPropertyBagEnumerable_1<TContainer>,
        }
        types {
            #[cfg(feature = "Unity+Properties+PropertyCollection_1+Enumerator")]
            pub Enumerator = crate::Unity::Properties::PropertyCollection_1_Enumerator<TContainer>;
            #[cfg(feature = "Unity+Properties+PropertyCollection_1+EnumeratorType")]
            pub EnumeratorType = crate::Unity::Properties::PropertyCollection_1_EnumeratorType<TContainer>;
        }
        methods {
            inst fn GetEnumerator() -> crate::Unity::Properties::PropertyCollection_1_Enumerator<TContainer>;
            inst fn System_Collections_Generic_IEnumerable_Unity_Properties_IProperty_TContainer___GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>> = "System.Collections.Generic.IEnumerable<Unity.Properties.IProperty<TContainer>>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_IEnumerable_1_0(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>>) = ".ctor";
            inst fn _ctor_IndexedCollectionPropertyBagEnumerable_1_2(enumerable: crate::Unity::Properties::IndexedCollectionPropertyBagEnumerable_1<TContainer>) = ".ctor";
            inst fn _ctor_List_1_1(properties: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>>) = ".ctor";
            static fn get_Empty() -> crate::Unity::Properties::PropertyCollection_1<TContainer>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+PropertyCollection_1+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Properties", "PropertyCollection`1/Enumerator", feature = "Unity+Properties+PropertyCollection_1+Enumerator")]
    struct PropertyCollection_1_Enumerator<TContainer> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Type: crate::Unity::Properties::PropertyCollection_1_EnumeratorType<TContainer>,
            pub m_Enumerator: __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>>,
            pub m_Properties: crate::System::Collections::Generic::List_1_Enumerator<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>,
            pub m_IndexedCollectionPropertyBag: crate::Unity::Properties::IndexedCollectionPropertyBagEnumerator_1<TContainer>,
            pub _Current_k__BackingField: __il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor_IEnumerator_1_0(enumerator: __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>>) = ".ctor";
            inst fn _ctor_IndexedCollectionPropertyBagEnumerator_1_2(enumerator: crate::Unity::Properties::IndexedCollectionPropertyBagEnumerator_1<TContainer>) = ".ctor";
            inst fn _ctor_List_1_Enumerator1(properties: crate::System::Collections::Generic::List_1_Enumerator<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>;
            inst fn set_Current(value: __il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+PropertyCollection_1+EnumeratorType")]
cordl_type! {
    #[il2cpp("Unity.Properties", "PropertyCollection`1/EnumeratorType")]
    enum PropertyCollection_1_EnumeratorType<TContainer>: i32 {
        Empty = 0i32,
        Enumerable = 1i32,
        IndexedCollectionPropertyBag = 3i32,
        List = 2i32,
    }
}
