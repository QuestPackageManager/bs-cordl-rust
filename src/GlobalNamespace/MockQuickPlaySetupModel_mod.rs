use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockQuickPlaySetupModel")]
cordl_type! {
    #[il2cpp("", "MockQuickPlaySetupModel", feature = "MockQuickPlaySetupModel")]
    class MockQuickPlaySetupModel: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IQuickPlaySetupModel,
        }
        fields {
            pub _quickPlaySetupData: __il::Gc<crate::GlobalNamespace::QuickPlaySetupData>,
        }
        methods {
            inst fn GetQuickPlaySetupAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::QuickPlaySetupData>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
