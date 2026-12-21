use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AssetReferenceUILabelRestriction")]
cordl_type! {
    #[il2cpp("UnityEngine", "AssetReferenceUILabelRestriction", feature = "UnityEngine+AssetReferenceUILabelRestriction")]
    class AssetReferenceUILabelRestriction: crate::UnityEngine::AssetReferenceUIRestriction {
        fields {
            pub m_AllowedLabels: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_CachedToString: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(allowedLabels: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn ValidateAsset_Il2CppString1(path: __il::Gc<__il::Il2CppString>) -> bool = "ValidateAsset";
            virtual(7) fn ValidateAsset_Object0(obj: __il::Gc<crate::UnityEngine::Object>) -> bool = "ValidateAsset";
            inst fn _ctor(allowedLabels: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
