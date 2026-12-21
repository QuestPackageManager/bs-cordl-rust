use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatGames+Analytics+Events+NavigationEventType")]
cordl_type! {
    #[il2cpp("BeatGames.Analytics.Events", "NavigationEventType", feature = "BeatGames+Analytics+Events+NavigationEventType")]
    class NavigationEventType: __il::Il2CppObject {
        fields {
            pub _Value_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(value: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(value: __il::Gc<__il::Il2CppString>) = ".ctor";
            static fn get_CancelDrag() -> __il::Gc<crate::BeatGames::Analytics::Events::NavigationEventType>;
            static fn get_Click() -> __il::Gc<crate::BeatGames::Analytics::Events::NavigationEventType>;
            static fn get_Drag() -> __il::Gc<crate::BeatGames::Analytics::Events::NavigationEventType>;
            static fn get_Impression() -> __il::Gc<crate::BeatGames::Analytics::Events::NavigationEventType>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
