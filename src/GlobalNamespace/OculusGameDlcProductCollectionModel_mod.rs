use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusGameDlcProductCollectionModel")]
cordl_type! {
    #[il2cpp("", "OculusGameDlcProductCollectionModel", feature = "OculusGameDlcProductCollectionModel")]
    class OculusGameDlcProductCollectionModel: __il::Il2CppObject {
        fields {
            pub _gameDlcIdToProductData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::OculusGameDlcProductSO>>>,
        }
        methods {
            inst fn GetGameDlcProductData(gameDlcId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::OculusGameDlcProductSO>;
            ctor fn New(gameDlcProducts: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OculusGameDlcProductSO>>>);
            inst fn _ctor(gameDlcProducts: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OculusGameDlcProductSO>>>) = ".ctor";
        }
    }
}
