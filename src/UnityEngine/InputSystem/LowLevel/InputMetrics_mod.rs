use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputMetrics")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputMetrics", feature = "UnityEngine+InputSystem+LowLevel+InputMetrics")]
    struct InputMetrics {
        fields {
            pub _maxNumDevices_k__BackingField: i32,
            pub _currentNumDevices_k__BackingField: i32,
            pub _maxStateSizeInBytes_k__BackingField: i32,
            pub _currentStateSizeInBytes_k__BackingField: i32,
            pub _currentControlCount_k__BackingField: i32,
            pub _currentLayoutCount_k__BackingField: i32,
            pub _totalEventBytes_k__BackingField: i32,
            pub _totalEventCount_k__BackingField: i32,
            pub _totalUpdateCount_k__BackingField: i32,
            pub _totalEventProcessingTime_k__BackingField: f64,
            pub _totalEventLagTime_k__BackingField: f64,
        }
        methods {
            inst fn get_averageEventBytesPerFrame() -> f32;
            inst fn get_averageLagTimePerEvent() -> f64;
            inst fn get_averageProcessingTimePerEvent() -> f64;
            inst fn get_currentControlCount() -> i32;
            inst fn get_currentLayoutCount() -> i32;
            inst fn get_currentNumDevices() -> i32;
            inst fn get_currentStateSizeInBytes() -> i32;
            inst fn get_maxNumDevices() -> i32;
            inst fn get_maxStateSizeInBytes() -> i32;
            inst fn get_totalEventBytes() -> i32;
            inst fn get_totalEventCount() -> i32;
            inst fn get_totalEventLagTime() -> f64;
            inst fn get_totalEventProcessingTime() -> f64;
            inst fn get_totalUpdateCount() -> i32;
            inst fn set_currentControlCount(value: i32);
            inst fn set_currentLayoutCount(value: i32);
            inst fn set_currentNumDevices(value: i32);
            inst fn set_currentStateSizeInBytes(value: i32);
            inst fn set_maxNumDevices(value: i32);
            inst fn set_maxStateSizeInBytes(value: i32);
            inst fn set_totalEventBytes(value: i32);
            inst fn set_totalEventCount(value: i32);
            inst fn set_totalEventLagTime(value: f64);
            inst fn set_totalEventProcessingTime(value: f64);
            inst fn set_totalUpdateCount(value: i32);
        }
    }
}
