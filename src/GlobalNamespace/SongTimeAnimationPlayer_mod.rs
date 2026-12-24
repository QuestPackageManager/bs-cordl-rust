use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongTimeAnimationPlayer")]
cordl_type! {
    #[il2cpp("", "SongTimeAnimationPlayer", feature = "SongTimeAnimationPlayer")]
    class SongTimeAnimationPlayer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _animationClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
        }
        methods {
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
