use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongTimeToShaderWriter")]
cordl_type! {
    #[il2cpp("", "SongTimeToShaderWriter", feature = "SongTimeToShaderWriter")]
    class SongTimeToShaderWriter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
        }
        methods {
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
