use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IIndexedCollectionPropertyBagEnumerator_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IIndexedCollectionPropertyBagEnumerator`1", feature = "Unity+Properties+IIndexedCollectionPropertyBagEnumerator_1")]
    interface IIndexedCollectionPropertyBagEnumerator_1<TContainer>, contract = IIndexedCollectionPropertyBagEnumerator_1_Methods {
        methods {
            virtual(0) fn GetCount(container: __il::ByRefMut<TContainer>) -> i32;
            virtual(1) fn GetSharedProperty() -> __il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>;
            virtual(2) fn GetSharedPropertyState() -> crate::Unity::Properties::IndexedCollectionSharedPropertyState;
            virtual(3) fn SetSharedPropertyState(state: crate::Unity::Properties::IndexedCollectionSharedPropertyState);
        }
    }
}
