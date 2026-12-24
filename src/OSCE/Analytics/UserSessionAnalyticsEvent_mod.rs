use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Analytics+UserSessionAnalyticsEvent")]
cordl_type! {
    #[il2cpp("OSCE.Analytics", "UserSessionAnalyticsEvent", feature = "OSCE+Analytics+UserSessionAnalyticsEvent")]
    class UserSessionAnalyticsEvent: crate::OSCE::Analytics::BaseAnalyticsEvent, contract = UserSessionAnalyticsEvent_Methods {
        fields {
            pub user_id: __il::Gc<__il::Il2CppString>,
            pub session_id: __il::Gc<__il::Il2CppString>,
            pub session_time: i64,
            pub session_order: u32,
        }
        methods {
            virtual(13) fn ApplyBasicFields(manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>);
            virtual(12) fn ApplyTime(manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>, timestamp: i32);
            virtual(8) fn EventRequiresAnalyticsID() -> bool;
            inst fn GetIDForEvent(manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>) -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn GetIDType() -> crate::GlobalNamespace::IDType;
            ctor fn New();
            virtual(10) fn ReturnEventToPool();
            virtual(9) fn ReturnedToPool();
            inst fn _ctor() = ".ctor";
        }
    }
}
