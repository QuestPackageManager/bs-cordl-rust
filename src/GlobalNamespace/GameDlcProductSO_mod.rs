use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameDlcProductSO")]
cordl_type! {
    #[il2cpp("", "GameDlcProductSO", feature = "GameDlcProductSO")]
    class GameDlcProductSO: crate::GlobalNamespace::PersistentScriptableObject, contract = GameDlcProductSO_Methods, marker = UnityObject {
        fields {
            pub _gameDlcId: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_gameDlcId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
