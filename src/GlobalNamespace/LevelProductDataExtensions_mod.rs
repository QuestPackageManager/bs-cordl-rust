use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelProductDataExtensions")]
cordl_type! {
    #[il2cpp("", "LevelProductDataExtensions", feature = "LevelProductDataExtensions")]
    class LevelProductDataExtensions: __il::Il2CppObject {
        methods {
            static fn GetDiscontinuedLevelIds_IEnumerable_1__cordl_bool_Func_2_0<TLevelProductData>(levelProductsData: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TLevelProductData>>, isOwnershipDataValid: bool, isLevelOwned: __il::Gc<crate::System::Func_2<TLevelProductData, bool>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "GetDiscontinuedLevelIds";
            static fn GetDiscontinuedLevelIds_ILevelPackProductData_1_1(levelPackProductData: __il::Gc<crate::GlobalNamespace::ILevelPackProductData_1<__il::Gc<crate::GlobalNamespace::ILevelProductData>>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>> = "GetDiscontinuedLevelIds";
            static fn HasLevelPackEntitlement<TLevelProductData>(levelPackProductData: __il::Gc<crate::GlobalNamespace::ILevelPackProductData_1<TLevelProductData>>, isLevelOwned: __il::Gc<crate::System::Func_2<TLevelProductData, bool>>) -> bool;
            static fn IsDiscontinued(levelPackProductData: __il::Gc<crate::GlobalNamespace::ILevelPackProductData_1<__il::Gc<crate::GlobalNamespace::ILevelProductData>>>) -> bool;
        }
    }
}
