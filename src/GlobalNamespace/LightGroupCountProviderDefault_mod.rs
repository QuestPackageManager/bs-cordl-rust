use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightGroupCountProviderDefault")]
cordl_type! {
    #[il2cpp("", "LightGroupCountProviderDefault", feature = "LightGroupCountProviderDefault")]
    class LightGroupCountProviderDefault: crate::GlobalNamespace::LightGroupCountProvider {
        fields {
            pub _count: i32,
        }
        methods {
            virtual(5) fn GetColorCount() -> i32;
            virtual(6) fn GetFloatFxCount() -> i32;
            virtual(7) fn GetRotationCount(axis: crate::GlobalNamespace::LightGroupAxis) -> i32;
            virtual(8) fn GetTranslationCount(axis: crate::GlobalNamespace::LightGroupAxis) -> i32;
            ctor fn New_0();
            ctor fn New_i32_1(count: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(count: i32) = ".ctor";
            inst fn get_count() -> i32;
            virtual(4) fn get_numberOfElements() -> i32;
        }
    }
}
