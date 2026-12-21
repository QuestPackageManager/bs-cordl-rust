use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IndexedCollectionPropertyBag_2")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IndexedCollectionPropertyBag`2", feature = "Unity+Properties+IndexedCollectionPropertyBag_2")]
    class IndexedCollectionPropertyBag_2<TList, TElement>: crate::Unity::Properties::PropertyBag_1<TList> {
        implements {
            crate::Unity::Properties::ICollectionPropertyBagAccept_1<TList>,
            crate::Unity::Properties::ICollectionPropertyBag_2<TList, TElement>,
            crate::Unity::Properties::IConstructor,
            crate::Unity::Properties::IConstructorWithCount_1<TList>,
            crate::Unity::Properties::IIndexedCollectionPropertyBagEnumerator_1<TList>,
            crate::Unity::Properties::IIndexedProperties_1<TList>,
            crate::Unity::Properties::IListPropertyAccept_1<TList>,
            crate::Unity::Properties::IListPropertyBagAccept_1<TList>,
            crate::Unity::Properties::IListPropertyBag_2<TList, TElement>,
            crate::Unity::Properties::IPropertyBag,
            crate::Unity::Properties::IPropertyBag_1<TList>,
        }
        fields {
            pub m_Property: __il::Gc<crate::Unity::Properties::IndexedCollectionPropertyBag_2_ListElementProperty<TList, TElement>>,
        }
        types {
            #[cfg(feature = "Unity+Properties+IndexedCollectionPropertyBag_2+ListElementProperty")]
            pub ListElementProperty = crate::Unity::Properties::IndexedCollectionPropertyBag_2_ListElementProperty<TList, TElement>;
        }
        methods {
            virtual(12) fn GetProperties_0() -> crate::Unity::Properties::PropertyCollection_1<TList> = "GetProperties";
            virtual(13) fn GetProperties_ByRefMut1(container: __il::ByRefMut<TList>) -> crate::Unity::Properties::PropertyCollection_1<TList> = "GetProperties";
            virtual(25) fn InstantiateWithCount(count: i32) -> TList;
            ctor fn New();
            inst fn TryGetProperty(container: __il::ByRefMut<TList>, index: i32, property: __il::ByRefMut<__il::Gc<crate::Unity::Properties::IProperty_1<TList>>>) -> bool;
            inst fn Unity_Properties_ICollectionPropertyBagAccept_TList__Accept(visitor: __il::Gc<crate::Unity::Properties::ICollectionPropertyBagVisitor>, container: __il::ByRefMut<TList>) = "Unity.Properties.ICollectionPropertyBagAccept<TList>.Accept";
            inst fn Unity_Properties_IConstructorWithCount_TList__InstantiateWithCount(count: i32) -> TList = "Unity.Properties.IConstructorWithCount<TList>.InstantiateWithCount";
            inst fn Unity_Properties_IIndexedCollectionPropertyBagEnumerator_TList__GetCount(container: __il::ByRefMut<TList>) -> i32 = "Unity.Properties.IIndexedCollectionPropertyBagEnumerator<TList>.GetCount";
            inst fn Unity_Properties_IIndexedCollectionPropertyBagEnumerator_TList__GetSharedProperty() -> __il::Gc<crate::Unity::Properties::IProperty_1<TList>> = "Unity.Properties.IIndexedCollectionPropertyBagEnumerator<TList>.GetSharedProperty";
            inst fn Unity_Properties_IIndexedCollectionPropertyBagEnumerator_TList__GetSharedPropertyState() -> crate::Unity::Properties::IndexedCollectionSharedPropertyState = "Unity.Properties.IIndexedCollectionPropertyBagEnumerator<TList>.GetSharedPropertyState";
            inst fn Unity_Properties_IIndexedCollectionPropertyBagEnumerator_TList__SetSharedPropertyState(state: crate::Unity::Properties::IndexedCollectionSharedPropertyState) = "Unity.Properties.IIndexedCollectionPropertyBagEnumerator<TList>.SetSharedPropertyState";
            inst fn Unity_Properties_IListPropertyAccept_TList__Accept<TContainer>(visitor: __il::Gc<crate::Unity::Properties::IListPropertyVisitor>, property: __il::Gc<crate::Unity::Properties::Property_2<TContainer, TList>>, container: __il::ByRefMut<TContainer>, list: __il::ByRefMut<TList>) = "Unity.Properties.IListPropertyAccept<TList>.Accept";
            inst fn Unity_Properties_IListPropertyBagAccept_TList__Accept(visitor: __il::Gc<crate::Unity::Properties::IListPropertyBagVisitor>, list: __il::ByRefMut<TList>) = "Unity.Properties.IListPropertyBagAccept<TList>.Accept";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+IndexedCollectionPropertyBag_2+ListElementProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IndexedCollectionPropertyBag`2/ListElementProperty", feature = "Unity+Properties+IndexedCollectionPropertyBag_2+ListElementProperty")]
    class IndexedCollectionPropertyBag_2_ListElementProperty<TList, TElement>: crate::Unity::Properties::Property_2<TList, TElement> {
        implements {
            crate::Unity::Properties::IListElementProperty,
        }
        fields {
            pub m_Index: i32,
            pub m_IsReadOnly: bool,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<TList>) -> TElement;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<TList>, value: TElement);
            inst fn _ctor() = ".ctor";
            inst fn get_Index() -> i32;
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
