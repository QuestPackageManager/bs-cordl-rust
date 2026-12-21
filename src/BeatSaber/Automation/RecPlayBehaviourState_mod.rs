use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Automation+RecPlayBehaviourState")]
cordl_type! {
    #[il2cpp("BeatSaber.Automation", "RecPlayBehaviourState", feature = "BeatSaber+Automation+RecPlayBehaviourState")]
    class RecPlayBehaviourState: __il::Il2CppObject {
        fields {
            pub recording: bool,
            pub playback: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
