use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IOVRSceneComponent")]
cordl_type! {
    #[il2cpp("", "IOVRSceneComponent", feature = "IOVRSceneComponent")]
    interface IOVRSceneComponent, contract = IOVRSceneComponent_Methods {
        methods {
            virtual(0) fn Initialize();
        }
    }
}
