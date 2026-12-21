use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StyledUITemplates+ColorOverrideOption")]
cordl_type! {
    #[il2cpp("StyledUITemplates", "ColorOverrideOption", feature = "StyledUITemplates+ColorOverrideOption")]
    class ColorOverrideOption: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::StyledUITemplates::ColorOverrideOption>>,
        }
        fields {
            pub _override: bool,
            pub _useFixedColor: bool,
            pub _fixedColor: crate::UnityEngine::Color,
            pub _scriptableObjectColor: __il::Gc<crate::GlobalNamespace::ColorSO>,
        }
        methods {
            inst fn Equals_ColorOverrideOption0(other: __il::Gc<crate::StyledUITemplates::ColorOverrideOption>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_0();
            ctor fn New_ColorOverrideOption1(other: __il::Gc<crate::StyledUITemplates::ColorOverrideOption>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ColorOverrideOption1(other: __il::Gc<crate::StyledUITemplates::ColorOverrideOption>) = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn get_fixedColor() -> crate::UnityEngine::Color;
            inst fn get_overrideEnabled() -> bool;
            inst fn get_scriptableObjectColor() -> __il::Gc<crate::GlobalNamespace::ColorSO>;
            inst fn get_useFixedColor() -> bool;
            inst fn set_fixedColor(value: crate::UnityEngine::Color);
            inst fn set_overrideEnabled(value: bool);
            inst fn set_scriptableObjectColor(value: __il::Gc<crate::GlobalNamespace::ColorSO>);
            inst fn set_useFixedColor(value: bool);
        }
    }
}
