use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IExperimentModel")]
cordl_type! {
    #[il2cpp("", "IExperimentModel", feature = "IExperimentModel")]
    interface IExperimentModel, contract = IExperimentModel_Methods {
        methods {
            virtual(0) fn IsEmployee() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(1) fn IsInTest(data: __il::Gc<crate::GlobalNamespace::IExperimentData>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
        }
    }
}
