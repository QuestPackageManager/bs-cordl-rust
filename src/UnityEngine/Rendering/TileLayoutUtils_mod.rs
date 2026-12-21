use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+TileLayoutUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "TileLayoutUtils", feature = "UnityEngine+Rendering+TileLayoutUtils")]
    class TileLayoutUtils: __il::Il2CppObject {
        methods {
            static fn TryLayoutByCol(src: crate::UnityEngine::RectInt, tileSize: u32, main: __il::ByRefMut<crate::UnityEngine::RectInt>, other: __il::ByRefMut<crate::UnityEngine::RectInt>) -> bool;
            static fn TryLayoutByRow(src: crate::UnityEngine::RectInt, tileSize: u32, main: __il::ByRefMut<crate::UnityEngine::RectInt>, other: __il::ByRefMut<crate::UnityEngine::RectInt>) -> bool;
            static fn TryLayoutByTiles(src: crate::UnityEngine::RectInt, tileSize: u32, main: __il::ByRefMut<crate::UnityEngine::RectInt>, topRow: __il::ByRefMut<crate::UnityEngine::RectInt>, rightCol: __il::ByRefMut<crate::UnityEngine::RectInt>, topRight: __il::ByRefMut<crate::UnityEngine::RectInt>) -> bool;
        }
    }
}
