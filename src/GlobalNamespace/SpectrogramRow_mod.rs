use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SpectrogramRow")]
cordl_type! {
    #[il2cpp("", "SpectrogramRow", feature = "SpectrogramRow")]
    class SpectrogramRow: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _meshRenderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::MeshRenderer>>>,
            pub _dataIndex: i32,
            pub _spectrogramData: __il::Gc<crate::GlobalNamespace::BasicSpectrogramData>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
