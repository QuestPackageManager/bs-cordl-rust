use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoExperimentModel")]
cordl_type! {
    #[il2cpp("", "NoExperimentModel", feature = "NoExperimentModel")]
    class NoExperimentModel: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IExperimentModel,
        }
        methods {
            inst fn IsEmployee() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn IsInTest(data: __il::Gc<crate::GlobalNamespace::IExperimentData>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
