use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IQuickPlaySetupModel")]
cordl_type! {
    #[il2cpp("", "IQuickPlaySetupModel", feature = "IQuickPlaySetupModel")]
    interface IQuickPlaySetupModel, contract = IQuickPlaySetupModel_Methods {
        methods {
            virtual(0) fn GetQuickPlaySetupAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::QuickPlaySetupData>>>;
        }
    }
}
