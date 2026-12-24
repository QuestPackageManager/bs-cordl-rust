use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILevelPackProductDataContainer_2")]
cordl_type! {
    #[il2cpp("", "ILevelPackProductDataContainer`2", feature = "ILevelPackProductDataContainer_2")]
    interface ILevelPackProductDataContainer_2<TLevelPackProductData, TLevelProductData>, contract = ILevelPackProductDataContainer_2_Methods {
        methods {
            virtual(1) fn SetLevelPackProductData(newProductPack: TLevelPackProductData);
            virtual(0) fn get_levelPackProductData() -> TLevelPackProductData;
        }
    }
}
