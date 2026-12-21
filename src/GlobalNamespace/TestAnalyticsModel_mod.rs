use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TestAnalyticsModel")]
cordl_type! {
    #[il2cpp("", "TestAnalyticsModel", feature = "TestAnalyticsModel")]
    class TestAnalyticsModel: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IAnalyticsModel,
        }
        methods {
            inst fn LogClick(clickType: __il::Gc<__il::Il2CppString>, clickData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn LogEditAvatarEvent(eventType: __il::Gc<__il::Il2CppString>, avatarEventData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn LogEvent(eventType: __il::Gc<__il::Il2CppString>, eventData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn LogExposure(exposureType: __il::Gc<__il::Il2CppString>, exposureData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn LogImpression(impressionType: __il::Gc<__il::Il2CppString>, impressionData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn LogSessionEvent(eventType: crate::GlobalNamespace::BeatSaberSessionEventType, _cordl__: i32);
            ctor fn New();
            inst fn OpenDataPrivacyPage();
            inst fn _ctor() = ".ctor";
            inst fn get_supportsOpenDataPrivacyPage() -> bool;
        }
    }
}
