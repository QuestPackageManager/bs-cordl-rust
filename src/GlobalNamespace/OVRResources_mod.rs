use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRResources")]
cordl_type! {
    #[il2cpp("", "OVRResources", feature = "OVRResources")]
    class OVRResources: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            static fn Load_Il2CppString0(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Object> = "Load";
            static fn Load_Il2CppString1<T>(path: __il::Gc<__il::Il2CppString>) -> T = "Load";
            ctor fn New();
            static fn SetResourceBundle(bundle: __il::Gc<crate::UnityEngine::AssetBundle>);
            inst fn _ctor() = ".ctor";
        }
    }
}
