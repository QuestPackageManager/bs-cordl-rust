use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TerrainCallbacks")]
cordl_type! {
    #[il2cpp("UnityEngine", "TerrainCallbacks", feature = "UnityEngine+TerrainCallbacks")]
    class TerrainCallbacks: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+TerrainCallbacks+HeightmapChangedCallback")]
            pub HeightmapChangedCallback = crate::UnityEngine::TerrainCallbacks_HeightmapChangedCallback;
            #[cfg(feature = "UnityEngine+TerrainCallbacks+TextureChangedCallback")]
            pub TextureChangedCallback = crate::UnityEngine::TerrainCallbacks_TextureChangedCallback;
        }
        methods {
            static fn InvokeHeightmapChangedCallback(terrainData: __il::Gc<crate::UnityEngine::TerrainData>, heightRegion: crate::UnityEngine::RectInt, synched: bool);
            static fn InvokeTextureChangedCallback(terrainData: __il::Gc<crate::UnityEngine::TerrainData>, textureName: __il::Gc<__il::Il2CppString>, texelRegion: crate::UnityEngine::RectInt, synched: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TerrainCallbacks+HeightmapChangedCallback")]
cordl_type! {
    #[il2cpp("UnityEngine", "TerrainCallbacks/HeightmapChangedCallback", feature = "UnityEngine+TerrainCallbacks+HeightmapChangedCallback")]
    class TerrainCallbacks_HeightmapChangedCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(terrain: __il::Gc<crate::UnityEngine::Terrain>, heightRegion: crate::UnityEngine::RectInt, synched: bool);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TerrainCallbacks+TextureChangedCallback")]
cordl_type! {
    #[il2cpp("UnityEngine", "TerrainCallbacks/TextureChangedCallback", feature = "UnityEngine+TerrainCallbacks+TextureChangedCallback")]
    class TerrainCallbacks_TextureChangedCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(terrain: __il::Gc<crate::UnityEngine::Terrain>, textureName: __il::Gc<__il::Il2CppString>, texelRegion: crate::UnityEngine::RectInt, synched: bool);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
