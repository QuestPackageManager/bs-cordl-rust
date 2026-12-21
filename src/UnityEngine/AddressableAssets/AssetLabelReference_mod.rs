use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+AssetLabelReference")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "AssetLabelReference", feature = "UnityEngine+AddressableAssets+AssetLabelReference")]
    class AssetLabelReference: __il::Il2CppObject {
        implements {
            crate::UnityEngine::AddressableAssets::IKeyEvaluator,
        }
        fields {
            pub m_LabelString: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn RuntimeKeyIsValid() -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_RuntimeKey() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_labelString() -> __il::Gc<__il::Il2CppString>;
            inst fn set_labelString(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
