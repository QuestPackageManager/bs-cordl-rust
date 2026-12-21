use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightGroupCountProvider")]
cordl_type! {
    #[il2cpp("", "LightGroupCountProvider", feature = "LightGroupCountProvider")]
    class LightGroupCountProvider: __il::Il2CppObject {
        methods {
            virtual(5) fn GetColorCount() -> i32;
            virtual(6) fn GetFloatFxCount() -> i32;
            virtual(7) fn GetRotationCount(axis: crate::GlobalNamespace::LightGroupAxis) -> i32;
            virtual(8) fn GetTranslationCount(axis: crate::GlobalNamespace::LightGroupAxis) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_numberOfElements() -> i32;
        }
    }
}
