use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IAdditionalContentModel")]
cordl_type! {
    #[il2cpp("", "IAdditionalContentModel", feature = "IAdditionalContentModel")]
    interface IAdditionalContentModel, contract = IAdditionalContentModel_Methods {
        methods {
            virtual(3) fn IsPackBetterBuyThanLevelAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::IsPackBetterBuyThanLevelResult>>;
            virtual(5) fn OpenGameDlcProductStoreAsync(gameDlcId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            virtual(2) fn OpenLevelPackProductStoreAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            virtual(4) fn OpenLevelProductStoreAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            virtual(6) fn OpenStore(uri: __il::Gc<__il::Il2CppString>);
            virtual(0) fn add_didInvalidateDataEvent(value: __il::Gc<crate::System::Action>);
            virtual(1) fn remove_didInvalidateDataEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
