use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TextureProcessor3DAsset")]
cordl_type! {
    #[il2cpp("", "TextureProcessor3DAsset", feature = "TextureProcessor3DAsset")]
    class TextureProcessor3DAsset: crate::UnityEngine::Playables::PlayableAsset, marker = UnityObject {
        implements {
            crate::UnityEngine::Timeline::ITimelineClipAsset,
        }
        fields {
            pub _template: __il::Gc<crate::GlobalNamespace::TextureProcessor3DBehaviour>,
        }
        methods {
            virtual(6) fn CreatePlayable(graph: crate::UnityEngine::Playables::PlayableGraph, gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> crate::UnityEngine::Playables::Playable;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_clipCaps() -> crate::UnityEngine::Timeline::ClipCaps;
        }
    }
}
