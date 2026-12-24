use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRMesh")]
cordl_type! {
    #[il2cpp("", "OVRMesh", feature = "OVRMesh")]
    class OVRMesh: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _dataProvider: __il::Gc<crate::GlobalNamespace::OVRMesh_IOVRMeshDataProvider>,
            pub _meshType: crate::GlobalNamespace::OVRMesh_MeshType,
            pub _loadedMeshType: crate::GlobalNamespace::OVRMesh_MeshType,
            pub _mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub _IsInitialized_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "OVRMesh+IOVRMeshDataProvider")]
            IOVRMeshDataProvider = crate::GlobalNamespace::OVRMesh_IOVRMeshDataProvider;
            #[cfg(feature = "OVRMesh+MeshType")]
            pub MeshType = crate::GlobalNamespace::OVRMesh_MeshType;
        }
        methods {
            inst fn Awake();
            inst fn GetMeshType() -> crate::GlobalNamespace::OVRMesh_MeshType;
            inst fn Initialize(meshType: crate::GlobalNamespace::OVRMesh_MeshType);
            ctor fn New();
            inst fn SetMeshType(_cordl_type: crate::GlobalNamespace::OVRMesh_MeshType);
            inst fn ShouldInitialize() -> bool;
            inst fn TransformOvrpMesh(ovrpMesh: __il::Gc<crate::GlobalNamespace::OVRPlugin_Mesh>, mesh: __il::Gc<crate::UnityEngine::Mesh>);
            inst fn _ctor() = ".ctor";
            inst fn get_IsInitialized() -> bool;
            inst fn get_Mesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn set_IsInitialized(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_OVRMesh+IOVRMeshDataProvider")]
cordl_type! {
    #[il2cpp("", "OVRMesh/IOVRMeshDataProvider", feature = "OVRMesh+IOVRMeshDataProvider")]
    interface OVRMesh_IOVRMeshDataProvider, contract = OVRMesh_IOVRMeshDataProvider_Methods {
        methods {
            virtual(0) fn GetMeshType() -> crate::GlobalNamespace::OVRMesh_MeshType;
        }
    }
}
#[cfg(feature = "cordl_class_OVRMesh+MeshType")]
cordl_type! {
    #[il2cpp("", "OVRMesh/MeshType")]
    enum OVRMesh_MeshType: i32 {
        HandLeft = 0i32,
        HandRight = 1i32,
        None = -1i32,
        XRHandLeft = 4i32,
        XRHandRight = 5i32,
    }
}
