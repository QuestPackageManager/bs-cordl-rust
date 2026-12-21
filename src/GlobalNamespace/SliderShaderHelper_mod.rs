use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SliderShaderHelper")]
cordl_type! {
    #[il2cpp("", "SliderShaderHelper", feature = "SliderShaderHelper")]
    class SliderShaderHelper: __il::Il2CppObject {
        methods {
            static fn EnableSaberAttraction(materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, enableSaberAttraction: bool);
            static fn SetColor(materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, color: crate::UnityEngine::Color);
            static fn SetHeadNoteJump(materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, halfJumpDuration: f32, headNoteGravity: f32);
            static fn SetInitialProperties_Color_f32_f32__cordl_bool__cordl_bool__cordl_bool__cordl_bool_f32_0(materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, sliderColor: crate::UnityEngine::Color, sliderZLength: f32, sliderLength: f32, headFadeout: bool, tailFadeout: bool, hasHeadNote: bool, hasTailNote: bool, randomValue: f32) = "SetInitialProperties";
            static fn SetInitialProperties_SliderController1(materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, sliderController: __il::Gc<crate::GlobalNamespace::SliderController>) = "SetInitialProperties";
            static fn SetJumpSpeedAndDistance(materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, noteJumpSpeed: f32, noteJumpDistance: f32);
            static fn SetNoteJump(materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, propertyId: i32, halfJumpDuration: f32, noteGravity: f32);
            static fn SetSaberAttractionPoint(materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, attractPoint: crate::UnityEngine::Vector3);
            static fn SetTailHeadNoteJumpOffsetDifference(materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, tailHeadNoteJumpOffsetDifference: f32);
            static fn SetTailNoteJump(materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, halfJumpDuration: f32, headNoteGravity: f32);
            static fn SetTimeSinceHeadNoteJump(materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, _cordl_time: f32);
            static fn UpdateMaterialPropertyBlock(materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, sliderController: __il::Gc<crate::GlobalNamespace::SliderController>, variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::IVariableMovementDataProvider>, jumpOffsetYProvider: __il::Gc<crate::GlobalNamespace::IJumpOffsetYProvider>, timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>, timeSinceHeadNoteJump: f32);
        }
    }
}
