use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MirrorCamera")]
cordl_type! {
    #[il2cpp("", "MirrorCamera", feature = "MirrorCamera")]
    class MirrorCamera: crate::UnityEngine::MonoBehaviour {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
