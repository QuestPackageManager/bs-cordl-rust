use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IConstructorWithCount_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IConstructorWithCount`1", feature = "Unity+Properties+IConstructorWithCount_1")]
    interface IConstructorWithCount_1<T>, contract = IConstructorWithCount_1_Methods {
        implements {
            crate::Unity::Properties::IConstructor,
        }
        methods {
            virtual(0) fn InstantiateWithCount(count: i32) -> T;
        }
    }
}
