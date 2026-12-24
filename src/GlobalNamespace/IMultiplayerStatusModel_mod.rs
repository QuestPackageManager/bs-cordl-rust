use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMultiplayerStatusModel")]
cordl_type! {
    #[il2cpp("", "IMultiplayerStatusModel", feature = "IMultiplayerStatusModel")]
    interface IMultiplayerStatusModel, contract = IMultiplayerStatusModel_Methods {
        methods {
            virtual(0) fn GetMultiplayerStatusAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::MultiplayerStatusData>>>;
        }
    }
}
