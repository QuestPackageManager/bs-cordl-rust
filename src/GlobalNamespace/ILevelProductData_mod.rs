use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILevelProductData")]
cordl_type! {
    #[il2cpp("", "ILevelProductData", feature = "ILevelProductData")]
    interface ILevelProductData {
        methods {
            virtual(1) fn get_displayMode() -> crate::GlobalNamespace::ProductDisplayMode;
            virtual(0) fn get_levelId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
