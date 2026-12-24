use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tweening+SongTimeTweeningManager")]
cordl_type! {
    #[il2cpp("Tweening", "SongTimeTweeningManager", feature = "Tweening+SongTimeTweeningManager")]
    class SongTimeTweeningManager: crate::Tweening::TweeningManager, marker = UnityObject {
        fields {
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
        }
        methods {
            virtual(4) fn GetTime() -> f32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
