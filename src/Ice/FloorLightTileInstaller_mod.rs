use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Ice+FloorLightTileInstaller")]
cordl_type! {
    #[il2cpp("Ice", "FloorLightTileInstaller", feature = "Ice+FloorLightTileInstaller")]
    class FloorLightTileInstaller: crate::Zenject::ScriptableObjectInstaller, marker = UnityObject {
        fields {
            pub _floorLightTilePrefab: __il::Gc<crate::Ice::FloorLightTile>,
        }
        methods {
            virtual(6) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
