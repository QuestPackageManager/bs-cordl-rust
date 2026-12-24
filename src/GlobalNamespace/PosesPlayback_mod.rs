use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PosesPlayback")]
cordl_type! {
    #[il2cpp("", "PosesPlayback", feature = "PosesPlayback")]
    class PosesPlayback: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _logger: __il::Gc<crate::GlobalNamespace::IBeatSaberLogger>,
            pub _transforms: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _data: __il::Gc<crate::GlobalNamespace::PosesRecordingData>,
            pub _keyframeIndex: i32,
        }
        methods {
            inst fn Init(poseObjects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PoseObject>>>, data: __il::Gc<crate::GlobalNamespace::PosesRecordingData>, logger: __il::Gc<crate::GlobalNamespace::IBeatSaberLogger>);
            ctor fn New();
            inst fn PlaybackTick(_cordl_time: f32);
            inst fn StartPlayback();
            inst fn StopPlayback();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
