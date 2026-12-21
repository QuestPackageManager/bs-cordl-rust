use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+HableCurve")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "HableCurve", feature = "UnityEngine+Rendering+HableCurve")]
    class HableCurve: __il::Il2CppObject {
        fields {
            pub _whitePoint_k__BackingField: f32,
            pub _inverseWhitePoint_k__BackingField: f32,
            pub _x0_k__BackingField: f32,
            pub _x1_k__BackingField: f32,
            pub segments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::HableCurve_Segment>>>,
            pub uniforms: __il::Gc<crate::UnityEngine::Rendering::HableCurve_Uniforms>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+HableCurve+DirectParams")]
            pub DirectParams = crate::UnityEngine::Rendering::HableCurve_DirectParams;
            #[cfg(feature = "UnityEngine+Rendering+HableCurve+Segment")]
            pub Segment = crate::UnityEngine::Rendering::HableCurve_Segment;
            #[cfg(feature = "UnityEngine+Rendering+HableCurve+Uniforms")]
            pub Uniforms = crate::UnityEngine::Rendering::HableCurve_Uniforms;
        }
        methods {
            inst fn AsSlopeIntercept(m: __il::ByRefMut<f32>, b: __il::ByRefMut<f32>, x0: f32, x1: f32, y0: f32, y1: f32);
            inst fn Eval(x: f32) -> f32;
            inst fn EvalDerivativeLinearGamma(m: f32, b: f32, g: f32, x: f32) -> f32;
            inst fn Init(toeStrength: f32, toeLength: f32, shoulderStrength: f32, shoulderLength: f32, shoulderAngle: f32, gamma: f32);
            inst fn InitSegments(srcParams: crate::UnityEngine::Rendering::HableCurve_DirectParams);
            ctor fn New();
            inst fn SolveAB(lnA: __il::ByRefMut<f32>, B: __il::ByRefMut<f32>, x0: f32, y0: f32, m: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_inverseWhitePoint() -> f32;
            inst fn get_whitePoint() -> f32;
            inst fn get_x0() -> f32;
            inst fn get_x1() -> f32;
            inst fn set_inverseWhitePoint(value: f32);
            inst fn set_whitePoint(value: f32);
            inst fn set_x0(value: f32);
            inst fn set_x1(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+HableCurve+DirectParams")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "HableCurve/DirectParams", feature = "UnityEngine+Rendering+HableCurve+DirectParams")]
    struct HableCurve_DirectParams {
        fields {
            pub x0: f32,
            pub y0: f32,
            pub x1: f32,
            pub y1: f32,
            pub W: f32,
            pub overshootX: f32,
            pub overshootY: f32,
            pub gamma: f32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+HableCurve+Segment")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "HableCurve/Segment", feature = "UnityEngine+Rendering+HableCurve+Segment")]
    class HableCurve_Segment: __il::Il2CppObject {
        fields {
            pub offsetX: f32,
            pub offsetY: f32,
            pub scaleX: f32,
            pub scaleY: f32,
            pub lnA: f32,
            pub B: f32,
        }
        methods {
            inst fn Eval(x: f32) -> f32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+HableCurve+Uniforms")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "HableCurve/Uniforms", feature = "UnityEngine+Rendering+HableCurve+Uniforms")]
    class HableCurve_Uniforms: __il::Il2CppObject {
        fields {
            pub parent: __il::Gc<crate::UnityEngine::Rendering::HableCurve>,
        }
        methods {
            ctor fn New(parent: __il::Gc<crate::UnityEngine::Rendering::HableCurve>);
            inst fn _ctor(parent: __il::Gc<crate::UnityEngine::Rendering::HableCurve>) = ".ctor";
            inst fn get_curve() -> crate::UnityEngine::Vector4;
            inst fn get_midSegmentA() -> crate::UnityEngine::Vector4;
            inst fn get_midSegmentB() -> crate::UnityEngine::Vector4;
            inst fn get_shoSegmentA() -> crate::UnityEngine::Vector4;
            inst fn get_shoSegmentB() -> crate::UnityEngine::Vector4;
            inst fn get_toeSegmentA() -> crate::UnityEngine::Vector4;
            inst fn get_toeSegmentB() -> crate::UnityEngine::Vector4;
        }
    }
}
