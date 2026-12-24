use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IIndexedProperties_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IIndexedProperties`1", feature = "Unity+Properties+IIndexedProperties_1")]
    interface IIndexedProperties_1<TContainer>, contract = IIndexedProperties_1_Methods {
        methods {
            virtual(0) fn TryGetProperty(container: __il::ByRefMut<TContainer>, index: i32, property: __il::ByRefMut<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>) -> bool;
        }
    }
}
