use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILightTransformGroup")]
cordl_type! {
    #[il2cpp("", "ILightTransformGroup", feature = "ILightTransformGroup")]
    interface ILightTransformGroup, contract = ILightTransformGroup_Methods {
        implements {
            crate::GlobalNamespace::ILightGroup,
        }
        methods {
            virtual(3) fn get_mirrorX() -> bool;
            virtual(4) fn get_mirrorY() -> bool;
            virtual(5) fn get_mirrorZ() -> bool;
            virtual(6) fn get_transformGroupType() -> crate::GlobalNamespace::LightTransformGroupType;
            virtual(0) fn get_xTransformsCount() -> i32;
            virtual(1) fn get_yTransformsCount() -> i32;
            virtual(2) fn get_zTransformsCount() -> i32;
        }
    }
}
