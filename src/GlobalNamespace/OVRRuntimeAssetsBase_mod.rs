use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRRuntimeAssetsBase")]
cordl_type! {
    #[il2cpp("", "OVRRuntimeAssetsBase", feature = "OVRRuntimeAssetsBase")]
    class OVRRuntimeAssetsBase: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        methods {
            static fn LoadAsset<T>(assetInstance: __il::ByRefMut<T>, assetName: __il::Gc<__il::Il2CppString>, onCreateAsset: __il::Gc<crate::System::Action_1<T>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
