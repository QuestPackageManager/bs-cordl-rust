use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+SerializedVirtualizationData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "SerializedVirtualizationData", feature = "UnityEngine+UIElements+SerializedVirtualizationData")]
    class SerializedVirtualizationData: __il::Il2CppObject {
        fields {
            pub scrollOffset: crate::UnityEngine::Vector2,
            pub firstVisibleIndex: i32,
            pub contentPadding: f32,
            pub contentHeight: f32,
            pub anchoredItemIndex: i32,
            pub anchorOffset: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
