use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IndexedCollectionPropertyBagEnumerator_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IndexedCollectionPropertyBagEnumerator`1", feature = "Unity+Properties+IndexedCollectionPropertyBagEnumerator_1")]
    struct IndexedCollectionPropertyBagEnumerator_1<TContainer> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Impl: __il::Gc<crate::Unity::Properties::IIndexedCollectionPropertyBagEnumerator_1<TContainer>>,
            pub m_Previous: crate::Unity::Properties::IndexedCollectionSharedPropertyState,
            pub m_Container: TContainer,
            pub m_Position: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(_cordl_impl: __il::Gc<crate::Unity::Properties::IIndexedCollectionPropertyBagEnumerator_1<TContainer>>, container: TContainer) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>;
        }
    }
}
