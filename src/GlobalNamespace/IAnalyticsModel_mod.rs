use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IAnalyticsModel")]
cordl_type! {
    #[il2cpp("", "IAnalyticsModel", feature = "IAnalyticsModel")]
    interface IAnalyticsModel, contract = IAnalyticsModel_Methods {
        methods {
            virtual(5) fn LogClick(clickType: __il::Gc<__il::Il2CppString>, clickData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            virtual(3) fn LogEditAvatarEvent(eventType: __il::Gc<__il::Il2CppString>, eventData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            virtual(2) fn LogEvent(eventType: __il::Gc<__il::Il2CppString>, eventData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            virtual(7) fn LogExposure(exposureType: __il::Gc<__il::Il2CppString>, exposureData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            virtual(6) fn LogImpression(impressionType: __il::Gc<__il::Il2CppString>, impressionData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            virtual(4) fn LogSessionEvent(eventType: crate::GlobalNamespace::BeatSaberSessionEventType, timeSinceSessionStart: i32);
            virtual(1) fn OpenDataPrivacyPage();
            virtual(0) fn get_supportsOpenDataPrivacyPage() -> bool;
        }
    }
}
