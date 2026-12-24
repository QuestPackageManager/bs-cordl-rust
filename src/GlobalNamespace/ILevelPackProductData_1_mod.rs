use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILevelPackProductData_1")]
cordl_type! {
    #[il2cpp("", "ILevelPackProductData`1", feature = "ILevelPackProductData_1")]
    interface ILevelPackProductData_1<TLevelProductData>, contract = ILevelPackProductData_1_Methods {
        methods {
            virtual(1) fn get_displayMode() -> crate::GlobalNamespace::ProductDisplayMode;
            virtual(0) fn get_levelPackId() -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn get_levelProductsData() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<TLevelProductData>>;
        }
    }
}
