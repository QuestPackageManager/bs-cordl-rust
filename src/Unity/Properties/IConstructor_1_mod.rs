use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IConstructor_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IConstructor`1", feature = "Unity+Properties+IConstructor_1")]
    interface IConstructor_1<T>, contract = IConstructor_1_Methods {
        implements {
            crate::Unity::Properties::IConstructor,
        }
        methods {
            virtual(0) fn Instantiate() -> T;
        }
    }
}
