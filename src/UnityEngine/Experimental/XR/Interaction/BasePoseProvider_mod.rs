use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+XR+Interaction+BasePoseProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.XR.Interaction", "BasePoseProvider", feature = "UnityEngine+Experimental+XR+Interaction+BasePoseProvider")]
    class BasePoseProvider: crate::UnityEngine::MonoBehaviour, contract = BasePoseProvider_Methods, marker = UnityObject {
        methods {
            virtual(4) fn GetPoseFromProvider(output: __il::ByRefMut<crate::UnityEngine::Pose>) -> crate::UnityEngine::SpatialTracking::PoseDataFlags;
            ctor fn New();
            virtual(5) fn TryGetPoseFromProvider(output: __il::ByRefMut<crate::UnityEngine::Pose>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
