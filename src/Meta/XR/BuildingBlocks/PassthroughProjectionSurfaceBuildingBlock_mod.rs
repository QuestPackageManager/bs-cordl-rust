use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+BuildingBlocks+PassthroughProjectionSurfaceBuildingBlock")]
cordl_type! {
    #[il2cpp("Meta.XR.BuildingBlocks", "PassthroughProjectionSurfaceBuildingBlock", feature = "Meta+XR+BuildingBlocks+PassthroughProjectionSurfaceBuildingBlock")]
    class PassthroughProjectionSurfaceBuildingBlock: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub projectionObject: __il::Gc<crate::UnityEngine::MeshFilter>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
