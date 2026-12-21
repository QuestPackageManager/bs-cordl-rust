use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LensFlareDataElementSRP")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LensFlareDataElementSRP", feature = "UnityEngine+Rendering+LensFlareDataElementSRP")]
    class LensFlareDataElementSRP: __il::Il2CppObject {
        fields {
            pub lensFlareDataSRP: __il::Gc<crate::UnityEngine::Rendering::LensFlareDataSRP>,
            pub visible: bool,
            pub position: f32,
            pub positionOffset: crate::UnityEngine::Vector2,
            pub angularOffset: f32,
            pub translationScale: crate::UnityEngine::Vector2,
            pub ringThickness: f32,
            pub hoopFactor: f32,
            pub noiseAmplitude: f32,
            pub noiseFrequency: i32,
            pub noiseSpeed: f32,
            pub shapeCutOffSpeed: f32,
            pub shapeCutOffRadius: f32,
            pub m_LocalIntensity: f32,
            pub lensFlareTexture: __il::Gc<crate::UnityEngine::Texture>,
            pub uniformScale: f32,
            pub sizeXY: crate::UnityEngine::Vector2,
            pub allowMultipleElement: bool,
            pub m_Count: i32,
            pub preserveAspectRatio: bool,
            pub rotation: f32,
            pub tintColorType: crate::UnityEngine::Rendering::SRPLensFlareColorType,
            pub tint: crate::UnityEngine::Color,
            pub tintGradient: __il::Gc<crate::UnityEngine::Rendering::TextureGradient>,
            pub blendMode: crate::UnityEngine::Rendering::SRPLensFlareBlendMode,
            pub autoRotate: bool,
            pub flareType: crate::UnityEngine::Rendering::SRPLensFlareType,
            pub modulateByLightColor: bool,
            pub isFoldOpened: bool,
            pub distribution: crate::UnityEngine::Rendering::SRPLensFlareDistribution,
            pub lengthSpread: f32,
            pub positionCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub scaleCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub seed: i32,
            pub colorGradient: __il::Gc<crate::UnityEngine::Gradient>,
            pub m_IntensityVariation: f32,
            pub positionVariation: crate::UnityEngine::Vector2,
            pub scaleVariation: f32,
            pub rotationVariation: f32,
            pub enableRadialDistortion: bool,
            pub targetSizeDistortion: crate::UnityEngine::Vector2,
            pub distortionCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub distortionRelativeToCenter: bool,
            pub m_FallOff: f32,
            pub m_EdgeOffset: f32,
            pub m_SideCount: i32,
            pub m_SdfRoundness: f32,
            pub inverseSDF: bool,
            pub uniformAngle: f32,
            pub uniformAngleCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
        }
        methods {
            inst fn Clone() -> __il::Gc<crate::UnityEngine::Rendering::LensFlareDataElementSRP>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_count() -> i32;
            inst fn get_edgeOffset() -> f32;
            inst fn get_fallOff() -> f32;
            inst fn get_intensityVariation() -> f32;
            inst fn get_localIntensity() -> f32;
            inst fn get_sdfRoundness() -> f32;
            inst fn get_sideCount() -> i32;
            inst fn set_count(value: i32);
            inst fn set_edgeOffset(value: f32);
            inst fn set_fallOff(value: f32);
            inst fn set_intensityVariation(value: f32);
            inst fn set_localIntensity(value: f32);
            inst fn set_sdfRoundness(value: f32);
            inst fn set_sideCount(value: i32);
        }
    }
}
