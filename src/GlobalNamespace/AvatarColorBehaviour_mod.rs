use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AvatarColorBehaviour")]
cordl_type! {
    #[il2cpp("", "AvatarColorBehaviour", feature = "AvatarColorBehaviour")]
    class AvatarColorBehaviour: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub _startColor: crate::UnityEngine::Color,
            pub _endColor: crate::UnityEngine::Color,
            pub _easeType: crate::GlobalNamespace::EaseType,
            pub _avatarVisualController: __il::Gc<crate::BeatSaber::AvatarCore::AvatarVisualController>,
            pub _duration: f32,
        }
        methods {
            ctor fn New();
            virtual(13) fn OnGraphStart(playable: crate::UnityEngine::Playables::Playable);
            virtual(16) fn OnPlayableDestroy(playable: crate::UnityEngine::Playables::Playable);
            virtual(20) fn ProcessFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData, playerData: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
