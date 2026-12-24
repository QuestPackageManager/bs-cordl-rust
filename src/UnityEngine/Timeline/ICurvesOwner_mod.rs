use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+ICurvesOwner")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "ICurvesOwner", feature = "UnityEngine+Timeline+ICurvesOwner")]
    interface ICurvesOwner, contract = ICurvesOwner_Methods {
        methods {
            virtual(3) fn CreateCurves(curvesClipName: __il::Gc<__il::Il2CppString>);
            virtual(5) fn get_asset() -> __il::Gc<crate::UnityEngine::Object>;
            virtual(6) fn get_assetOwner() -> __il::Gc<crate::UnityEngine::Object>;
            virtual(0) fn get_curves() -> __il::Gc<crate::UnityEngine::AnimationClip>;
            virtual(4) fn get_defaultCurvesName() -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn get_duration() -> f64;
            virtual(1) fn get_hasCurves() -> bool;
            virtual(7) fn get_targetTrack() -> __il::Gc<crate::UnityEngine::Timeline::TrackAsset>;
        }
    }
}
