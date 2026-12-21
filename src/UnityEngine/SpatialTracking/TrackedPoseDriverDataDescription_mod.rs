use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SpatialTracking+TrackedPoseDriverDataDescription")]
cordl_type! {
    #[il2cpp("UnityEngine.SpatialTracking", "TrackedPoseDriverDataDescription", feature = "UnityEngine+SpatialTracking+TrackedPoseDriverDataDescription")]
    class TrackedPoseDriverDataDescription: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+SpatialTracking+TrackedPoseDriverDataDescription+PoseData")]
            pub PoseData = crate::UnityEngine::SpatialTracking::TrackedPoseDriverDataDescription_PoseData;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+SpatialTracking+TrackedPoseDriverDataDescription+PoseData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.SpatialTracking", "TrackedPoseDriverDataDescription/PoseData", feature = "UnityEngine+SpatialTracking+TrackedPoseDriverDataDescription+PoseData")]
    struct TrackedPoseDriverDataDescription_PoseData {
        fields {
            pub PoseNames: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub Poses: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::SpatialTracking::TrackedPoseDriver_TrackedPose>>,
        }
    }
}
