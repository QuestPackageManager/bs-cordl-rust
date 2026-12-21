use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Analytics+Model+TelemetryModel")]
cordl_type! {
    #[il2cpp("Analytics.Model", "TelemetryModel", feature = "Analytics+Model+TelemetryModel")]
    class TelemetryModel: __il::Il2CppObject {
        fields {
            pub _analyticsEventDispatcher: __il::Gc<crate::BeatGames::Analytics::AnalyticsEventsDispatcher>,
            pub _queuedEvents: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, i32>>>,
        }
        methods {
            ctor fn New();
            inst fn SendAppLoadingEvent(eventName: __il::Gc<__il::Il2CppString>, msDuration: i32);
            inst fn SendLevelLoadingEvent(eventName: __il::Gc<__il::Il2CppString>, levelKey: __il::Gc<__il::Il2CppString>, msDuration: i32, intValue: i32);
            inst fn SendPromoEvent(eventName: __il::Gc<__il::Il2CppString>, promoId: __il::Gc<__il::Il2CppString>, count: i32);
            inst fn SetEventDispatcher(newAnalyticsEventsDispatcher: __il::Gc<crate::BeatGames::Analytics::AnalyticsEventsDispatcher>);
            inst fn _ctor() = ".ctor";
            inst fn get_analyticsEventsDispatcher() -> __il::Gc<crate::BeatGames::Analytics::AnalyticsEventsDispatcher>;
        }
    }
}
