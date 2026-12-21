use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AveragingValueRecorder")]
cordl_type! {
    #[il2cpp("", "AveragingValueRecorder", feature = "AveragingValueRecorder")]
    class AveragingValueRecorder: __il::Il2CppObject {
        fields {
            pub _averageWindowDuration: f32,
            pub _historyValuesPerSecond: f32,
            pub _historyValuesCount: i32,
            pub _averageWindowValues: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::GlobalNamespace::AveragingValueRecorder_AverageValueData>>,
            pub _historyValues: __il::Gc<crate::System::Collections::Generic::Queue_1<f32>>,
            pub _time: f32,
            pub _historyTime: f32,
            pub _averageValue: f32,
            pub _averageWindowValuesDuration: f32,
            pub _lastValue: f32,
        }
        types {
            #[cfg(feature = "AveragingValueRecorder+AverageValueData")]
            pub AverageValueData = crate::GlobalNamespace::AveragingValueRecorder_AverageValueData;
        }
        methods {
            inst fn GetAverageValue() -> f32;
            inst fn GetHistoryValues() -> __il::Gc<crate::System::Collections::Generic::Queue_1<f32>>;
            inst fn GetLastValue() -> f32;
            ctor fn New(averageWindowDuration: f32, historyWindowDuration: f32, historyValuesPerSecond: f32);
            inst fn Update(value: f32, deltaTime: f32);
            inst fn _ctor(averageWindowDuration: f32, historyWindowDuration: f32, historyValuesPerSecond: f32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_AveragingValueRecorder+AverageValueData")]
cordl_type! {
    #[il2cpp("", "AveragingValueRecorder/AverageValueData", feature = "AveragingValueRecorder+AverageValueData")]
    struct AveragingValueRecorder_AverageValueData {
        fields {
            pub _value_k__BackingField: f32,
            pub _time_k__BackingField: f32,
        }
        methods {
            inst fn _ctor(value: f32, _cordl_time: f32) = ".ctor";
            inst fn get_time() -> f32;
            inst fn get_value() -> f32;
            inst fn set_time(value: f32);
            inst fn set_value(value: f32);
        }
    }
}
