use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SelectLevelPackDestination")]
cordl_type! {
    #[il2cpp("", "SelectLevelPackDestination", feature = "SelectLevelPackDestination")]
    class SelectLevelPackDestination: crate::GlobalNamespace::MenuDestination {
        fields {
            pub beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>,
        }
        methods {
            ctor fn New(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>);
            inst fn _ctor(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>) = ".ctor";
        }
    }
}
