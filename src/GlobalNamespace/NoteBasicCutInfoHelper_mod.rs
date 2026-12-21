use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteBasicCutInfoHelper")]
cordl_type! {
    #[il2cpp("", "NoteBasicCutInfoHelper", feature = "NoteBasicCutInfoHelper")]
    class NoteBasicCutInfoHelper: __il::Il2CppObject {
        consts {
            kMinBladeSpeedForCut: f32 = 2f32;
        }
        methods {
            static fn GetBasicCutInfo(noteTransform: __il::Gc<crate::UnityEngine::Transform>, colorType: crate::GlobalNamespace::ColorType, cutDirection: crate::GlobalNamespace::NoteCutDirection, saberType: crate::GlobalNamespace::SaberType, saberBladeSpeed: f32, cutDirVec: crate::UnityEngine::Vector3, cutAngleTolerance: f32, directionOK: __il::ByRefMut<bool>, speedOK: __il::ByRefMut<bool>, saberTypeOK: __il::ByRefMut<bool>, cutDirDeviation: __il::ByRefMut<f32>, cutDirAngle: __il::ByRefMut<f32>);
        }
    }
}
