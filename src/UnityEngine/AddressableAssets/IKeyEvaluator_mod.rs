use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+IKeyEvaluator")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "IKeyEvaluator", feature = "UnityEngine+AddressableAssets+IKeyEvaluator")]
    interface IKeyEvaluator, contract = IKeyEvaluator_Methods {
        methods {
            virtual(1) fn RuntimeKeyIsValid() -> bool;
            virtual(0) fn get_RuntimeKey() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
