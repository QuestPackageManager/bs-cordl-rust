use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightGroupCountProviderComposite")]
cordl_type! {
    #[il2cpp("", "LightGroupCountProviderComposite", feature = "LightGroupCountProviderComposite")]
    class LightGroupCountProviderComposite: crate::GlobalNamespace::LightGroupCountProvider {
        fields {
            pub _sets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightGroupCountProviderComposite_SetCounts>>>,
        }
        types {
            #[cfg(feature = "LightGroupCountProviderComposite+SetCounts")]
            pub SetCounts = crate::GlobalNamespace::LightGroupCountProviderComposite_SetCounts;
        }
        methods {
            virtual(5) fn GetColorCount() -> i32;
            virtual(6) fn GetFloatFxCount() -> i32;
            virtual(7) fn GetRotationCount(axis: crate::GlobalNamespace::LightGroupAxis) -> i32;
            virtual(8) fn GetTranslationCount(axis: crate::GlobalNamespace::LightGroupAxis) -> i32;
            inst fn Max(selector: __il::Gc<crate::System::Func_2<__il::Gc<crate::GlobalNamespace::LightGroupCountProviderComposite_SetCounts>, i32>>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_numberOfElements() -> i32;
            inst fn get_sets() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::LightGroupCountProviderComposite_SetCounts>>>;
        }
    }
}
#[cfg(feature = "cordl_class_LightGroupCountProviderComposite+SetCounts")]
cordl_type! {
    #[il2cpp("", "LightGroupCountProviderComposite/SetCounts", feature = "LightGroupCountProviderComposite+SetCounts")]
    class LightGroupCountProviderComposite_SetCounts: __il::Il2CppObject {
        fields {
            pub _colorCount: i32,
            pub _floatFxCount: i32,
            pub _rotationXCount: i32,
            pub _rotationYCount: i32,
            pub _rotationZCount: i32,
            pub _translationXCount: i32,
            pub _translationYCount: i32,
            pub _translationZCount: i32,
        }
        methods {
            inst fn GetMaxCount() -> i32;
            inst fn GetRotationCount(axis: crate::GlobalNamespace::LightGroupAxis) -> i32;
            inst fn GetTranslationCount(axis: crate::GlobalNamespace::LightGroupAxis) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_colorCount() -> i32;
            inst fn get_floatFxCount() -> i32;
            inst fn get_rotationXCount() -> i32;
            inst fn get_rotationYCount() -> i32;
            inst fn get_rotationZCount() -> i32;
            inst fn get_translationXCount() -> i32;
            inst fn get_translationYCount() -> i32;
            inst fn get_translationZCount() -> i32;
        }
    }
}
