use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IndexedCollectionPropertyBagEnumerable_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IndexedCollectionPropertyBagEnumerable`1", feature = "Unity+Properties+IndexedCollectionPropertyBagEnumerable_1")]
    struct IndexedCollectionPropertyBagEnumerable_1<TContainer> {
        fields {
            pub m_Impl: __il::Gc<crate::Unity::Properties::IIndexedCollectionPropertyBagEnumerator_1<TContainer>>,
            pub m_Container: TContainer,
        }
        methods {
            inst fn GetEnumerator() -> crate::Unity::Properties::IndexedCollectionPropertyBagEnumerator_1<TContainer>;
            inst fn _ctor(_cordl_impl: __il::Gc<crate::Unity::Properties::IIndexedCollectionPropertyBagEnumerator_1<TContainer>>, container: TContainer) = ".ctor";
        }
    }
}
