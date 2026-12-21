use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusTestExperiment")]
cordl_type! {
    #[il2cpp("", "OculusTestExperiment", feature = "OculusTestExperiment")]
    class OculusTestExperiment: __il::Il2CppObject {
        fields {
            pub _experimentModel: __il::Gc<crate::GlobalNamespace::IExperimentModel>,
        }
        consts {
            kIsInTest1Key: &'static str = "beatsaber_experiments:test_parameter";
        }
        types {
            #[cfg(feature = "OculusTestExperiment+ExperimentData")]
            pub ExperimentData = crate::GlobalNamespace::OculusTestExperiment_ExperimentData;
        }
        methods {
            inst fn Init();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OculusTestExperiment+ExperimentData")]
cordl_type! {
    #[il2cpp("", "OculusTestExperiment/ExperimentData", feature = "OculusTestExperiment+ExperimentData")]
    class OculusTestExperiment_ExperimentData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IExperimentData,
        }
        fields {
            pub _experimentPlatformKey: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(experimentPlatformKey: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(experimentPlatformKey: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_experimentPlatformKey() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
