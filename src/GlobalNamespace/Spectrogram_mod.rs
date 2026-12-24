use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Spectrogram")]
cordl_type! {
    #[il2cpp("", "Spectrogram", feature = "Spectrogram")]
    class Spectrogram: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _setAsGlobal: bool,
            pub _meshRenderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::MeshRenderer>>>,
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _spectrogramData: __il::Gc<crate::GlobalNamespace::BasicSpectrogramData>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_materialPropertyBlock() -> __il::Gc<crate::UnityEngine::MaterialPropertyBlock>;
        }
    }
}
