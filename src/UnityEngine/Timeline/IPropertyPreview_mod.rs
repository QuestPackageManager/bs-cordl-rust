use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+IPropertyPreview")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "IPropertyPreview", feature = "UnityEngine+Timeline+IPropertyPreview")]
    interface IPropertyPreview, contract = IPropertyPreview_Methods {
        methods {
            virtual(0) fn GatherProperties(director: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>, driver: __il::Gc<crate::UnityEngine::Timeline::IPropertyCollector>);
        }
    }
}
