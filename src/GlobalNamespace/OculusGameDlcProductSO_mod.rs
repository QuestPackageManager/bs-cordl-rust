use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusGameDlcProductSO")]
cordl_type! {
    #[il2cpp("", "OculusGameDlcProductSO", feature = "OculusGameDlcProductSO")]
    class OculusGameDlcProductSO: crate::GlobalNamespace::GameDlcProductSO, marker = UnityObject {
        fields {
            pub _sku: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_sku() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
