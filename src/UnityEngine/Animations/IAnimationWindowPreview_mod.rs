use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Animations+IAnimationWindowPreview")]
cordl_type! {
    #[il2cpp("UnityEngine.Animations", "IAnimationWindowPreview", feature = "UnityEngine+Animations+IAnimationWindowPreview")]
    interface IAnimationWindowPreview, contract = IAnimationWindowPreview_Methods {
        methods {
            virtual(0) fn UpdatePreviewGraph(graph: crate::UnityEngine::Playables::PlayableGraph);
        }
    }
}
