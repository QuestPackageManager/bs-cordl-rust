use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+HashUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine", "HashUtilities", feature = "UnityEngine+HashUtilities")]
    class HashUtilities: __il::Il2CppObject {
        methods {
            static fn AppendHash(inHash: __il::ByRefMut<crate::UnityEngine::Hash128>, outHash: __il::ByRefMut<crate::UnityEngine::Hash128>);
        }
    }
}
