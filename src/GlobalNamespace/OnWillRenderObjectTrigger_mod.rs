use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OnWillRenderObjectTrigger")]
cordl_type! {
    #[il2cpp("", "OnWillRenderObjectTrigger", feature = "OnWillRenderObjectTrigger")]
    class OnWillRenderObjectTrigger: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _overrideShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _renderQueue: i32,
            pub _material: __il::Gc<crate::UnityEngine::Material>,
            pub _mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub _meshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub _meshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
        }
        methods {
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
        }
    }
}
