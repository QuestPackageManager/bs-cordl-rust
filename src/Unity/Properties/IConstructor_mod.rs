use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IConstructor")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IConstructor", feature = "Unity+Properties+IConstructor")]
    interface IConstructor, contract = IConstructor_Methods {
        methods {
            virtual(0) fn get_InstantiationKind() -> crate::Unity::Properties::InstantiationKind;
        }
    }
}
