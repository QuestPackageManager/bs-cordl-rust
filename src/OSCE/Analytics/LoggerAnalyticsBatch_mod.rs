use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Analytics+LoggerAnalyticsBatch")]
cordl_type! {
    #[il2cpp("OSCE.Analytics", "LoggerAnalyticsBatch", feature = "OSCE+Analytics+LoggerAnalyticsBatch")]
    class LoggerAnalyticsBatch: __il::Il2CppObject {
        implements {
            crate::OSCE::Networking::IPureCSharpPoolElement,
        }
        fields {
            pub logs: __il::Gc<crate::System::Collections::Generic::List_1<crate::OSCE::Analytics::LoggerAnalyticsEvent>>,
            pub _eventsToSend: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::OSCE::Analytics::BaseAnalyticsEvent>>>,
            pub _failedAttempts: i32,
            pub _CreatedByPool_k__BackingField: bool,
        }
        consts {
            FAILED_BATCH_RETRIES: i32 = 3i32;
        }
        methods {
            inst fn AddEvent(eventToSend: __il::Gc<crate::OSCE::Analytics::BaseAnalyticsEvent>);
            inst fn ApplyOtherBatch(otherBatch: __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>);
            inst fn ConvertEvents();
            ctor fn New();
            inst fn OnBatchFailed();
            inst fn ReturnedToPool();
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_CreatedByPool() -> bool;
            inst fn get_FailedAttempts() -> i32;
            inst fn set_CreatedByPool(value: bool);
        }
    }
}
