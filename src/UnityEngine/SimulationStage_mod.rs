use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SimulationStage")]
cordl_type! {
    #[il2cpp("UnityEngine", "SimulationStage")]
    enum SimulationStage: u16 {
        All = 7u16,
        None = 0u16,
        PrepareSimulation = 1u16,
        PublishSimulationResults = 4u16,
        RunSimulation = 2u16,
    }
}
