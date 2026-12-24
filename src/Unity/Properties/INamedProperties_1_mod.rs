use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+INamedProperties_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "INamedProperties`1", feature = "Unity+Properties+INamedProperties_1")]
    interface INamedProperties_1<TContainer>, contract = INamedProperties_1_Methods {
        methods {
            virtual(0) fn TryGetProperty(container: __il::ByRefMut<TContainer>, name: __il::Gc<__il::Il2CppString>, property: __il::ByRefMut<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>) -> bool;
        }
    }
}
