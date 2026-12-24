use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IExperimentData")]
cordl_type! {
    #[il2cpp("", "IExperimentData", feature = "IExperimentData")]
    interface IExperimentData, contract = IExperimentData_Methods {
        methods {
            virtual(0) fn get_experimentPlatformKey() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
