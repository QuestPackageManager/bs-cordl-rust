use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IKeyedProperties_2")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IKeyedProperties`2", feature = "Unity+Properties+IKeyedProperties_2")]
    interface IKeyedProperties_2<TContainer, TKey>, contract = IKeyedProperties_2_Methods {
        methods {
            virtual(0) fn TryGetProperty(container: __il::ByRefMut<TContainer>, key: TKey, property: __il::ByRefMut<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>) -> bool;
        }
    }
}
