use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorStyle")]
cordl_type! {
    #[il2cpp("", "ColorStyle", feature = "ColorStyle")]
    class ColorStyle: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IReadOnlyColorStyle,
            crate::System::ICloneable,
        }
        fields {
            pub _useScriptableObjectColor: bool,
            pub _color: crate::UnityEngine::Color,
            pub _colorSo: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _globalLightTintIntensity: f32,
            pub _gradient: bool,
            pub _useScriptableObjectGradientColors: bool,
            pub _color0: crate::UnityEngine::Color,
            pub _color1: crate::UnityEngine::Color,
            pub _color0So: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _color1So: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _gradientDirection: crate::GlobalNamespace::GradientDirection,
            pub _flipGradientColors: bool,
            pub _useMultiStepGradient: bool,
            pub _multiStepGradient: __il::Gc<crate::UnityEngine::Gradient>,
            pub _useScriptableObjectMultiStepGradient: bool,
            pub _multiStepGradientSo: __il::Gc<crate::GlobalNamespace::GradientSO>,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            static fn CloneGradient(gradient: __il::Gc<crate::UnityEngine::Gradient>) -> __il::Gc<crate::UnityEngine::Gradient>;
            inst fn Copy() -> __il::Gc<crate::GlobalNamespace::ColorStyle>;
            inst fn Lerp(from: __il::Gc<crate::GlobalNamespace::IReadOnlyColorStyle>, to: __il::Gc<crate::GlobalNamespace::IReadOnlyColorStyle>, t: f32, mask: crate::GlobalNamespace::LerpMask);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn get_color0() -> crate::UnityEngine::Color;
            inst fn get_color1() -> crate::UnityEngine::Color;
            inst fn get_flipGradientColors() -> bool;
            inst fn get_globalLightTintIntensity() -> f32;
            inst fn get_gradient() -> bool;
            inst fn get_gradientDirection() -> crate::GlobalNamespace::GradientDirection;
            inst fn get_multiStepGradient() -> __il::Gc<crate::UnityEngine::Gradient>;
            inst fn get_useMultiStepGradient() -> bool;
            inst fn get_useScriptableObjectColor() -> bool;
            inst fn set_color(value: crate::UnityEngine::Color);
            inst fn set_color0(value: crate::UnityEngine::Color);
            inst fn set_color1(value: crate::UnityEngine::Color);
            inst fn set_globalLightTintIntensity(value: f32);
            inst fn set_gradient(value: bool);
            inst fn set_gradientDirection(value: crate::GlobalNamespace::GradientDirection);
            inst fn set_multiStepGradient(value: __il::Gc<crate::UnityEngine::Gradient>);
            inst fn set_useMultiStepGradient(value: bool);
            inst fn set_useScriptableObjectColor(value: bool);
        }
    }
}
