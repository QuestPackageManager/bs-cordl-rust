use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+Events+SpaceshipUserEventBase")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.Events", "SpaceshipUserEventBase", feature = "BeatSaber+Analytics+Gameplay+Events+SpaceshipUserEventBase")]
    class SpaceshipUserEventBase: crate::OSCE::Analytics::BaseAnalyticsEvent {
        fields {
            pub seg_id: __il::Gc<__il::Il2CppString>,
            pub app_id: crate::System::Nullable_1<u64>,
            pub session_id: __il::Gc<__il::Il2CppString>,
            pub user_rid: crate::System::Nullable_1<i64>,
            pub seq_num: crate::System::Nullable_1<i32>,
            pub user_type: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(13) fn ApplyBasicFields(manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>);
            virtual(7) fn GetIDType() -> crate::GlobalNamespace::IDType;
            ctor fn New();
            virtual(10) fn ReturnEventToPool();
            inst fn _ctor() = ".ctor";
        }
    }
}
