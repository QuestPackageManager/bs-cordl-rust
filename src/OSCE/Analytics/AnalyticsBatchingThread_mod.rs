use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Analytics+AnalyticsBatchingThread")]
cordl_type! {
    #[il2cpp("OSCE.Analytics", "AnalyticsBatchingThread", feature = "OSCE+Analytics+AnalyticsBatchingThread")]
    class AnalyticsBatchingThread: __il::Il2CppObject {
        fields {
            pub _lock: __il::Gc<__il::Il2CppObject>,
            pub _batchingThread: __il::Gc<crate::System::Threading::Thread>,
            pub _manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>,
            pub _batchSendWaitEvent: __il::Gc<crate::System::Threading::AutoResetEvent>,
            pub _newBatchesToSend: __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>>>,
            pub _failedBatchesToRetry: __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>>>,
            pub _unsentThreadedEvents: __il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1<__il::Gc<crate::OSCE::Analytics::BaseAnalyticsEvent>>>,
            pub _activeSends: i32,
            pub _timeOfLastBatchSend: i32,
            pub _isThreadActive: bool,
        }
        methods {
            inst fn BatchSent();
            inst fn CollectThreadedMessagesIntoBatch(batchToSend: __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>) -> __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>;
            inst fn FlushToSingleBatch(batch: __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>) -> __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>;
            inst fn GetActiveSends() -> i32;
            inst fn IsBatchQueueEmpty() -> bool;
            ctor fn New(manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>);
            inst fn OnBatchAttempted();
            inst fn QueueBatch(batch: __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>);
            inst fn QueueThreadedMessage(newEvent: __il::Gc<crate::OSCE::Analytics::BaseAnalyticsEvent>);
            inst fn SendBatchFromThread(batchToSend: __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>, shouldFlush: bool);
            inst fn Shutdown();
            inst fn ThreadedBatchSender();
            inst fn TriggerAsyncSend();
            inst fn TriggerImmediateSend();
            inst fn _ctor(manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>) = ".ctor";
            inst fn get_TimeOfLastSend() -> i32;
        }
    }
}
