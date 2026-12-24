use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PreloadData")]
cordl_type! {
    #[il2cpp("UnityEngine", "PreloadData", feature = "UnityEngine+PreloadData")]
    class PreloadData: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            inst fn PreloadDataDontStripMe();
        }
    }
}
