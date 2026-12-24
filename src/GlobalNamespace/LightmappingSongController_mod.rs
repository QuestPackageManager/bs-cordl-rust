use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightmappingSongController")]
cordl_type! {
    #[il2cpp("", "LightmappingSongController", feature = "LightmappingSongController")]
    class LightmappingSongController: crate::GlobalNamespace::SongController, marker = UnityObject {
        methods {
            ctor fn New();
            virtual(5) fn PauseSong();
            virtual(6) fn ResumeSong();
            virtual(4) fn StopSong();
            inst fn _ctor() = ".ctor";
        }
    }
}
