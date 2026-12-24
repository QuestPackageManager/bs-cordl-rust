use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SDFArrayManager")]
cordl_type! {
    #[il2cpp("", "SDFArrayManager", feature = "SDFArrayManager")]
    class SDFArrayManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _sdfPointArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SDFPoint>>>,
            pub _sdfArrayValues: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _isInitialized: bool,
        }
        methods {
            inst fn Awake();
            inst fn InitIfNeeded();
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
