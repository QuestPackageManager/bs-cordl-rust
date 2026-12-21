use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Analytics+BaseAnalyticsEvent")]
cordl_type! {
    #[il2cpp("OSCE.Analytics", "BaseAnalyticsEvent", feature = "OSCE+Analytics+BaseAnalyticsEvent")]
    class BaseAnalyticsEvent: __il::Il2CppObject {
        implements {
            crate::OSCE::Networking::IPureCSharpPoolElement,
        }
        fields {
            pub client_time: i32,
            pub _logger_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _CreatedByPool_k__BackingField: bool,
        }
        methods {
            virtual(13) fn ApplyBasicFields(manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>);
            virtual(12) fn ApplyTime(manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, timestamp: i32);
            virtual(11) fn ConvertToLoggerEvent() -> crate::OSCE::Analytics::LoggerAnalyticsEvent;
            virtual(8) fn EventRequiresAnalyticsID() -> bool;
            virtual(7) fn GetIDType() -> crate::GlobalNamespace::IDType;
            ctor fn New();
            virtual(10) fn ReturnEventToPool();
            virtual(9) fn ReturnedToPool();
            inst fn _ctor() = ".ctor";
            inst fn get_CreatedByPool() -> bool;
            inst fn get_logger() -> __il::Gc<__il::Il2CppString>;
            inst fn set_CreatedByPool(value: bool);
            inst fn set_logger(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
