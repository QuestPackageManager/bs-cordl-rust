use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IReadOnlyColorStyle")]
cordl_type! {
    #[il2cpp("", "IReadOnlyColorStyle", feature = "IReadOnlyColorStyle")]
    interface IReadOnlyColorStyle, contract = IReadOnlyColorStyle_Methods {
        methods {
            virtual(1) fn get_color() -> crate::UnityEngine::Color;
            virtual(4) fn get_color0() -> crate::UnityEngine::Color;
            virtual(5) fn get_color1() -> crate::UnityEngine::Color;
            virtual(7) fn get_flipGradientColors() -> bool;
            virtual(2) fn get_globalLightTintIntensity() -> f32;
            virtual(3) fn get_gradient() -> bool;
            virtual(6) fn get_gradientDirection() -> crate::GlobalNamespace::GradientDirection;
            virtual(9) fn get_multiStepGradient() -> __il::Gc<crate::UnityEngine::Gradient>;
            virtual(8) fn get_useMultiStepGradient() -> bool;
            virtual(0) fn get_useScriptableObjectColor() -> bool;
        }
    }
}
