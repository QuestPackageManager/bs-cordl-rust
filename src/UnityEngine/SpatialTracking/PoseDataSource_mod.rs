use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SpatialTracking+PoseDataSource")]
cordl_type! {
    #[il2cpp("UnityEngine.SpatialTracking", "PoseDataSource", feature = "UnityEngine+SpatialTracking+PoseDataSource")]
    class PoseDataSource: __il::Il2CppObject {
        methods {
            static fn GetDataFromSource(poseSource: crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackedPose, resultPose: __il::ByRefMut<crate::UnityEngine::Pose>) -> crate::UnityEngine::SpatialTracking::PoseDataFlags;
            static fn GetNodePoseData(node: crate::UnityEngine::XR::XRNode, resultPose: __il::ByRefMut<crate::UnityEngine::Pose>) -> crate::UnityEngine::SpatialTracking::PoseDataFlags;
            static fn TryGetDataFromSource(poseSource: crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackedPose, resultPose: __il::ByRefMut<crate::UnityEngine::Pose>) -> bool;
        }
    }
}
