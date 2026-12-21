use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+Utility+AssetReferenceUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.Utility", "AssetReferenceUtilities", feature = "UnityEngine+AddressableAssets+Utility+AssetReferenceUtilities")]
    class AssetReferenceUtilities: __il::Il2CppObject {
        methods {
            static fn FormatName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
