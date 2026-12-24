use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GridElementController")]
cordl_type! {
    #[il2cpp("", "GridElementController", feature = "GridElementController")]
    class GridElementController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _gridPivotAnchor: __il::Gc<crate::UnityEngine::Transform>,
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _gridElementRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _gridPivotPropertyName: __il::Gc<__il::Il2CppString>,
            pub _gridElementIndexPropertyName: __il::Gc<__il::Il2CppString>,
            pub _idVector: crate::UnityEngine::Vector3,
            pub _gridPivotPropertyId: i32,
            pub _gridElementIndexPropertyId: i32,
            pub _isInitialized: bool,
        }
        methods {
            inst fn Awake();
            inst fn ConvertPositionToObjectSpace(worldSpacePivotPosition: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            inst fn Initialize();
            ctor fn New();
            inst fn SetGridMaterial(material: __il::Gc<crate::UnityEngine::Material>);
            inst fn _ctor() = ".ctor";
        }
    }
}
