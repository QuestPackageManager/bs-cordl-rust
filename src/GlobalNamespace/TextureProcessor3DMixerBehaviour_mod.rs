use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TextureProcessor3DMixerBehaviour")]
cordl_type! {
    #[il2cpp("", "TextureProcessor3DMixerBehaviour", feature = "TextureProcessor3DMixerBehaviour")]
    class TextureProcessor3DMixerBehaviour: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub _trackBinding: __il::Gc<crate::GlobalNamespace::TextureProcessor3D>,
        }
        methods {
            ctor fn New();
            virtual(20) fn ProcessFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData, playerData: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
