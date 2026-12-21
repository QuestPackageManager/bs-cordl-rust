use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AssetReferenceUIRestriction")]
cordl_type! {
    #[il2cpp("UnityEngine", "AssetReferenceUIRestriction", feature = "UnityEngine+AssetReferenceUIRestriction")]
    class AssetReferenceUIRestriction: crate::System::Attribute {
        methods {
            ctor fn New();
            virtual(8) fn ValidateAsset_Il2CppString1(path: __il::Gc<__il::Il2CppString>) -> bool = "ValidateAsset";
            virtual(7) fn ValidateAsset_Object0(obj: __il::Gc<crate::UnityEngine::Object>) -> bool = "ValidateAsset";
            inst fn _ctor() = ".ctor";
        }
    }
}
