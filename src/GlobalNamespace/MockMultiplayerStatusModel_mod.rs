use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockMultiplayerStatusModel")]
cordl_type! {
    #[il2cpp("", "MockMultiplayerStatusModel", feature = "MockMultiplayerStatusModel")]
    class MockMultiplayerStatusModel: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IMultiplayerStatusModel,
        }
        fields {
            pub _multiplayerStatusData: __il::Gc<crate::GlobalNamespace::MultiplayerStatusData>,
        }
        methods {
            inst fn GetMultiplayerStatusAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::MultiplayerStatusData>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
