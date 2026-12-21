use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+FontUpdateTracker")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "FontUpdateTracker", feature = "UnityEngine+UI+FontUpdateTracker")]
    class FontUpdateTracker: __il::Il2CppObject {
        methods {
            static fn RebuildForFont(f: __il::Gc<crate::UnityEngine::Font>);
            static fn TrackText(t: __il::Gc<crate::UnityEngine::UI::Text>);
            static fn UntrackText(t: __il::Gc<crate::UnityEngine::UI::Text>);
        }
    }
}
