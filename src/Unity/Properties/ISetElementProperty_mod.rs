use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ISetElementProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ISetElementProperty", feature = "Unity+Properties+ISetElementProperty")]
    interface ISetElementProperty, contract = ISetElementProperty_Methods {
        methods {
            virtual(0) fn get_ObjectKey() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
