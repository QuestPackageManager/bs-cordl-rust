use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Terrain")]
cordl_type! {
    #[il2cpp("UnityEngine", "Terrain", feature = "UnityEngine+Terrain")]
    class Terrain: crate::UnityEngine::Behaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn SetNeighbors(left: __il::Gc<crate::UnityEngine::Terrain>, top: __il::Gc<crate::UnityEngine::Terrain>, right: __il::Gc<crate::UnityEngine::Terrain>, bottom: __il::Gc<crate::UnityEngine::Terrain>);
            static fn SetNeighbors_Injected(_unity_self: crate::System::IntPtr, left: crate::System::IntPtr, top: crate::System::IntPtr, right: crate::System::IntPtr, bottom: crate::System::IntPtr);
            inst fn _ctor() = ".ctor";
            static fn get_activeTerrains() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Terrain>>>;
            inst fn get_allowAutoConnect() -> bool;
            static fn get_allowAutoConnect_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_groupingID() -> i32;
            static fn get_groupingID_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_terrainData() -> __il::Gc<crate::UnityEngine::TerrainData>;
            static fn get_terrainData_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
        }
    }
}
