use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IListElementProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IListElementProperty", feature = "Unity+Properties+IListElementProperty")]
    interface IListElementProperty, contract = IListElementProperty_Methods {
        methods {
            virtual(0) fn get_Index() -> i32;
        }
    }
}
